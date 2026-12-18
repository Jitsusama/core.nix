/**
 * What this machine says of itself that the fence's default reads: that
 * pi fences itself, from the declaration under the account's config
 * folder, and nothing where it says nothing.
 */

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { piFencesItself } from "../../../../lib/internal/fence/fence-machine-says.ts";

let home: string;

/** Lay `text` as the declaration under `config`. */
function declared(config: string, text: string): void {
	mkdirSync(join(config, "mycelium"), { recursive: true });
	writeFileSync(join(config, "mycelium", "declared.json"), text);
}

beforeEach(() => {
	home = mkdtempSync(join(tmpdir(), "fence-machine-says-"));
});

describe("whether this machine says pi fences itself", () => {
	it("reads it from the declaration under the account's config folder", () => {
		declared(join(home, ".config"), '{"pi_fences_itself":true,"agents":{}}');

		expect(piFencesItself({}, home), "under home").toBe(true);
	});

	it("follows the config folder its environment names", () => {
		const named = join(home, "named");
		declared(named, '{"pi_fences_itself":true}');

		expect(piFencesItself({ XDG_CONFIG_HOME: named }, home), "named").toBe(
			true,
		);
		expect(piFencesItself({ XDG_CONFIG_HOME: "" }, home), "unnamed").toBe(
			false,
		);
	});

	it("says it doesn't where the declaration is missing, unread or says anything but true", () => {
		expect(piFencesItself({}, home), "no declaration").toBe(false);
		for (const text of ["{", "null", "{}", '{"pi_fences_itself":"yes"}']) {
			declared(join(home, ".config"), text);
			expect(piFencesItself({}, home), text).toBe(false);
		}
	});
});
