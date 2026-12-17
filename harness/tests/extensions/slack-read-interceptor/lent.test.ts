/**
 * A watch for word of a Slack conversation the node reads as a direct
 * message, as a node does with what is lent to its machine: told its
 * newest message beside its sort, word is promised as of any thread.
 */
import { describe, expect, it } from "vitest";
import { begun, record, watching } from "./stand-ins.ts";

describe("a watch the node tells of a direct message it reads", () => {
	it("promises word, holding the wait as a job", async () => {
		const stage = watching();
		const { word, watched } = begun(stage);
		const read = record();
		const [told] = read.told;
		if (told === undefined) throw new Error("the record tells nothing");

		watched.heard.word({
			...read,
			told: [{ ...told, fields: { ...told.fields, sort: ["direct"] } }],
		});
		await Promise.resolve();

		expect(await word.promised, "whether word is promised").toBe(true);
		expect(stage.jobs.started, "jobs started").toEqual([
			expect.objectContaining({ kind: "sense" }),
		]);
	});
});
