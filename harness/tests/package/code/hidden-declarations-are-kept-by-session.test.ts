/**
 * A tool hides a declaration only through what its session kept.
 *
 * pi leaves a hidden declaration out of every request, the first
 * system message's tools included, so a name the code starts or stops
 * hiding takes one tool out of, or puts one into, the middle of the
 * list that leads a running session's request. Every tool after it
 * moves, the provider finds no cached prefix and the session's next
 * call writes its whole context again. On 16 December 2026 the old
 * name of the hypha tool was hidden so, and on one cloud machine 40 of
 * the 40 first calls after that restart missed their cache, 33 of them
 * reading nothing, at a list price of $150.23.
 *
 * So the names come from `hiddenAtHead`
 * (lib/internal/cache/head-hidden.ts), which answers with what the
 * session's head left out when it first ran, and a file that names
 * `hiddenDeclarations` without it is refused here.
 *
 * Only the file is read: one that calls `hiddenAtHead` and also hides a
 * name beside it is not found.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { packageFiles } from "./package-files.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The code read: what a session runs. */
const READ = /^(?:extensions|lib|host)\/.*\.m?ts$/;
const KEEPER = "lib/internal/cache/head-hidden.ts";

/** A loadout change that hides declarations, as code writes one. */
const HIDES = /\bhiddenDeclarations\s*:/;
const KEPT = /\bhiddenAtHead\(/;

/** How long a read of the whole package may take on a busy machine. */
const WALK = { timeout: 60_000 };

/** Whether a file's `text` hides a declaration past what its session kept. */
function hidesUnkept(text: string): boolean {
	return HIDES.test(text) && !KEPT.test(text);
}

describe("a hidden declaration", () => {
	it("is named through hiddenAtHead, which a session keeps", WALK, () => {
		const found = packageFiles(ROOT)
			.filter((file) => READ.test(file) && file !== KEEPER)
			.filter((file) => hidesUnkept(readFileSync(join(ROOT, file), "utf8")))
			.map(
				(file) =>
					`${file} hides a declaration by a list of its own: laying this will cost every running session its cache, since each tool after the name moves in the request's head. Take the names from hiddenAtHead (${KEEPER})`,
			);

		expect(found).toEqual([]);
	});

	it("is found written out, and passed where the session keeps it", () => {
		expect(
			hidesUnkept("prepareLoadout: () => ({ hiddenDeclarations: [OLD] }),"),
			"a list written out where it is hidden is one no session keeps",
		).toBe(true);
		expect(
			hidesUnkept(
				'const hidden = hiddenAtHead(pi, "hypha", [OLD]);\n' +
					"prepareLoadout: () => ({ hiddenDeclarations: hidden() }),",
			),
			"names taken from hiddenAtHead are the session's own",
		).toBe(false);
		expect(
			hidesUnkept("// hiddenDeclarations are pi's to filter"),
			"a comment that names the field hides nothing",
		).toBe(false);
	});
});
