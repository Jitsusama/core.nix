/**
 * The scrub asks each shape whether a text holds it before it replaces
 * any: a text that holds none is answered as it came with nothing made
 * for a shape, and one that holds some is scrubbed as it always was,
 * however often the same shape is asked.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import {
	scrubbedMark,
	scrubSecrets,
} from "../../../../lib/internal/secrets/secrets.ts";

const TOKEN = `ghp_${"a1B2".repeat(9)}`;
const OTHER = `ghp_${"c3D4".repeat(9)}`;
const KEY = `sk-ant-${"e5F6".repeat(6)}`;

afterEach(() => {
	vi.restoreAllMocks();
});

describe("a scrub that asks each shape first", () => {
	it("replaces nothing in a text that holds no shape", () => {
		const replaced = vi.spyOn(String.prototype, "replace");

		scrubSecrets("Reviewing a peer's change to the minute look", []);

		expect(replaced).not.toHaveBeenCalled();
	});

	it("walks its credentials and shapes making no step of a walk by `of`", () => {
		const known = [{ name: "KESTREL_TOKEN", value: OTHER }];
		const text = `the minute look sends ${OTHER}`;
		// Counted by hand: a spy walks its own records by `of` as it counts.
		const real = Array.prototype[Symbol.iterator];
		let walks = 0;
		Array.prototype[Symbol.iterator] = function walk(this: unknown[]) {
			walks += 1;
			return real.call(this);
		};
		let scrubbed: ReturnType<typeof scrubSecrets>;
		try {
			scrubbed = scrubSecrets(text, known);
		} finally {
			Array.prototype[Symbol.iterator] = real;
		}

		expect(walks, "walks by `of`, each an object a step").toBe(0);
		expect(scrubbed.text).toBe(
			`the minute look sends ${scrubbedMark("KESTREL_TOKEN")}`,
		);
	});

	it("answers a text that holds no shape as the very text it was given", () => {
		const text = "Reviewing a peer's change to the minute look";

		const scrubbed = scrubSecrets(text, []);

		expect(scrubbed.text).toBe(text);
		expect(scrubbed.kinds).toEqual([]);
	});

	it("marks every find of a shape, not the first alone", () => {
		const scrubbed = scrubSecrets(`one ${TOKEN} two ${OTHER} three`, []);

		expect(scrubbed.text).toBe(
			`one ${scrubbedMark("GitHub token")} two ${scrubbedMark("GitHub token")} three`,
		);
		expect(scrubbed.kinds).toEqual(["GitHub token", "GitHub token"]);
	});

	it("finds a shape at a text's start though the scrub before it found one further on", () => {
		// Neither the ask nor the replace reads a pattern's place as the
		// scrub before left it: both begin at a text's start.
		scrubSecrets(`${"padding ".repeat(20)}${TOKEN}`, []);

		const scrubbed = scrubSecrets(`${OTHER} and no more`, []);

		expect(scrubbed.text).toBe(`${scrubbedMark("GitHub token")} and no more`);
	});

	it("scrubs the same text the same way each time it is asked", () => {
		const text = `a ${TOKEN} beside ${KEY}`;

		const first = scrubSecrets(text, []);
		const second = scrubSecrets(text, []);

		expect(second).toEqual(first);
		expect(first.kinds).toEqual(["GitHub token", "Anthropic key"]);
	});
});
