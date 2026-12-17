/**
 * What a file read again keeps of what it read as before: all of it,
 * where its text is the same. A parse kept for a minute and then
 * replaced is garbage a collection of the whole heap has to find, and
 * a session at rest reads hundreds of files again each minute, many
 * of them touched and holding the very words they held.
 */
import { describe, expect, it } from "vitest";
import { rereads } from "../../../../lib/internal/files/reread.ts";

interface Said {
	readonly name: string;
	readonly at: string;
}

const said = (over: Partial<Said> = {}): string =>
	JSON.stringify({ name: "kestrel", at: "2026-12-16T20:00:00.000Z", ...over });

/**
 * A reader of what `said` makes, and how many texts it has parsed.
 * Its parse goes by `by`, where one is given, beside the text.
 */
function counted(by?: () => string) {
	let parses = 0;
	const read = rereads((text: string) => {
		parses += 1;
		return text === "" ? undefined : (JSON.parse(text) as Said);
	}, by);
	return { read, parses: () => parses };
}

describe("a text read again", () => {
	it("is parsed where nothing is handed with it", () => {
		const { read, parses } = counted();

		expect(read(said())).toEqual(JSON.parse(said()));
		expect(read(said())).toEqual(JSON.parse(said()));
		expect(parses()).toBe(2);
	});

	it("is parsed once more where it is first weighed, and never after", () => {
		const { read, parses } = counted();
		const first = read(said());

		const weighed = read(said(), first);
		const again = read(said(), weighed);

		expect(weighed).toEqual(first);
		expect(again).toBe(weighed);
		expect(read(said(), again)).toBe(weighed);
		expect(parses()).toBe(2);
	});

	it("is parsed where what it read as before came from another text", () => {
		const { read, parses } = counted();
		const weighed = read(said(), read(said()));

		const next = read(said({ name: "osprey" }), weighed);

		expect(next).toEqual({ name: "osprey", at: "2026-12-16T20:00:00.000Z" });
		expect(next).not.toBe(weighed);
		expect(parses()).toBe(3);
	});

	it("reads as nothing what parses to nothing, whatever it read as before", () => {
		const { read } = counted();
		const weighed = read(said(), read(said()));

		expect(read("", weighed)).toBeUndefined();
	});

	it("knows a later text for the one it last read as", () => {
		const { read } = counted();
		const later = said({ at: "2026-12-16T20:01:00.000Z" });
		const weighed = read(said(), read(said()));
		const next = read(later, weighed);

		expect(read(later, next)).toBe(next);
		expect(read(said(), next)).not.toBe(next);
		expect(read(said(), weighed)).toBe(weighed);
	});

	it("is parsed again where what its parse goes by has moved since", () => {
		let known = "one credential";
		const { read, parses } = counted(() => known);
		const weighed = read(said(), read(said()));
		const held = read(said(), weighed);

		known = "two credentials";
		const anew = read(said(), held);

		expect(held).toBe(weighed);
		expect(anew).toEqual(weighed);
		expect(anew).not.toBe(weighed);
		expect(read(said(), anew)).toBe(anew);
		expect(parses()).toBe(3);
	});
});
