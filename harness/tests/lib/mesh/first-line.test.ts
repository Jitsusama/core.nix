/**
 * The first whole line of a socket's text, read a piece at a time.
 */

import { describe, expect, it } from "vitest";
import { firstLine } from "../../../lib/mesh/first-line.ts";
import { charactersSearched } from "../../support/searched.ts";

/** `text` as a socket hands it over: pieces of `size` characters. */
function inPieces(text: string, size: number): string[] {
	const pieces: string[] = [];
	for (let from = 0; from < text.length; from += size) {
		pieces.push(text.slice(from, from + size));
	}
	return pieces;
}

describe("the first line of a socket's text", () => {
	it("tells the line whole, however many pieces it came in", () => {
		const heard: string[] = [];
		const read = firstLine((line) => heard.push(line));

		for (const piece of ['{"Ok":{"Ses', 'sions":[', "]}}\n"]) read(piece);

		expect(heard).toEqual(['{"Ok":{"Sessions":[]}}']);
	});

	it("tells nothing until the line has ended", () => {
		const heard: string[] = [];
		const read = firstLine((line) => heard.push(line));

		read('{"Ok":');
		read('"Watching"}');

		expect(heard).toEqual([]);
	});

	it("tells the first line once, and nothing that follows it", () => {
		const heard: string[] = [];
		const read = firstLine((line) => heard.push(line));

		read("first\nsecond\n");
		read("third\n");

		expect(heard).toEqual(["first"]);
	});

	it("searches a line that comes in many pieces once, not again at each piece", async () => {
		// A node at home answers with every session whole: 1.42 MB in
		// pieces of about 2 kB. A hundred sessions here, a piece at a time.
		const answer = JSON.stringify({
			Ok: {
				Sessions: Array.from({ length: 100 }, (_, at) => ({
					id: `session-${at}`,
					machine: "kestrel",
					state: "idle",
					title: "t".repeat(900),
				})),
			},
		});
		const heard: string[] = [];
		const read = firstLine((line) => heard.push(line));

		const characters = await charactersSearched("\n", () => {
			for (const piece of inPieces(`${answer}\n`, 2000)) read(piece);
		});

		expect(heard).toEqual([answer]);
		expect(
			characters,
			`the characters searched for the end of a ${answer.length} character line`,
		).toBeLessThan(answer.length * 2);
	});
});
