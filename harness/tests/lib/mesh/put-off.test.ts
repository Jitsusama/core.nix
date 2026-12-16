/**
 * Work put off to a day or an hour in a mesh message, and the times a
 * message may say that put nothing off. Each line here was sent on 16
 * December, the day the person asked for flow and not scheduling, or
 * is one of its like.
 */

import { describe, expect, it } from "vitest";
import { putOff, putOffSaid } from "../../../lib/mesh/put-off.ts";

/** Wednesday 16 December 2026, 20:25Z: when the lines here are read. */
const NOW = Date.parse("2026-12-16T20:25:00Z");

/** Each of `texts` said to put work off, named by its own words when it isn't. */
function saysEach(texts: string[]): void {
	for (const text of texts) {
		expect(putOff(text, NOW), text).toBeDefined();
	}
}

/** Each of `texts` let go unsaid, named by its own words when it isn't. */
function letsEachGo(texts: string[]): void {
	for (const text of texts) {
		expect(putOff(text, NOW), text).toBeUndefined();
	}
}

describe("work put off to a day or an hour", () => {
	it("is said where a day still to come is when it is done", () => {
		saysEach([
			"I send the count by Thursday.",
			"It is NOT BUILT: my head is due at its gate by 18:00Z Fri 18, and I send you its sha at the push.",
			"At the gate by 18:00Z Thu 17 Dec 2026.",
			"The builder that takes those literals out is mine by 18:00Z Mon 21 Dec.",
			"TAM70I: A PUSH, NOT A MERGE: the head promised for 23:00Z Thu.",
			"That waits for Friday's head.",
			"STILL OWED by this hypha: the seed mend (gate Fri 18 Dec, to your terms).",
			"Your dates stand (ZLYGP2 18:00Z Tue 22 Dec, 7JVYH1 18:00Z Fri 18 Dec).",
			"Its row is due Tue.",
			"I read the rest tomorrow.",
			"I date it past Tue 22 Dec.",
		]);
	});

	it("is said where an hour of today, an hour or more on, is when it is done", () => {
		saysEach([
			"A boot unit is owed by 22:00Z.",
			"The pack's whole redraw, promised pushed by 23:30Z.",
			"At the gate by 23:00Z Wed 16 Dec.",
		]);
		letsEachGo([
			"I ask its gate for it by 20:45Z and merge on pass.",
			"I answer by 21:00Z.",
		]);
	});

	it("is said of tonight only as a promise", () => {
		saysEach([
			"I'd drop it and merge tonight.",
			"The old system restarts tonight after 23:30Z.",
			"It is with you by tonight.",
		]);
		letsEachGo([
			"Why wait till tonight?",
			"What the first run does, and that tonight's count of ready trees is expected to read nought.",
		]);
	});

	it("names the words that put off, with those about them", () => {
		expect(
			putOff(
				"Core's half is merged. The other half is with a cell started from mine, at the harness gate by 18:00Z Thu 17 Dec; nothing else is open.",
				NOW,
			),
		).toBe(
			"The other half is with a cell started from mine, at the harness gate by 18:00Z Thu 17 Dec; nothing else is open.",
		);
		const long = `${"A long line that tells of much else first, and then more of it, ".repeat(3)}and the mend is mine by 18:00Z Mon 21 Dec, with what it rests on said after it at some length too.`;
		const words = putOff(long, NOW) ?? "";
		expect(words).toContain("the mend is mine by 18:00Z Mon 21 Dec");
		expect(words).toMatch(/^\.\.\./);
		expect(words).toMatch(/\.\.\.$/);
		expect(words.length).toBeLessThan(long.length);
	});
});

describe("a time that puts nothing off", () => {
	it("is one that only reports, which the clock shows has passed", () => {
		letsEachGo([
			"MERGED as 7fe244521a4e at 18:49:04Z Wed 16 Dec, parents 3d6a47cf0d27 and 188a2a21646e.",
			"The merge landed at 20:07:43Z.",
			"PB20AK on 84c8e002 (clock read 20:25Z Wed 16 Dec).",
			"For card 281 (18:20Z to 19:20Z Wed 16 Dec; read 19:23Z).",
			"Pushed 20:02Z Wed 16 Dec, at its gate.",
			"It was at its gate by 18:00Z Wed 16 Dec, as said.",
			"It merged by 19:00Z.",
			"Tuesday's merge took the row out.",
			"#ops from 9 Dec 22:13:46Z: 42 repeats.",
			"I promised it on 14 Dec and it fell.",
		]);
	});

	it("is one told of and not promised", () => {
		letsEachGo([
			"It is the mend of the flake, two days ahead of its date (18:00Z Fri 18 Dec).",
			"The date for this was 18:00Z Mon 21 Dec; met.",
			"MERGED by the loop after its gate, 21 hours inside its day (18:00Z Thu 17 Dec).",
			"IT IS PAST THE GATE, not due Monday.",
			"The bucket drops it at 12 days, so today's sixteen are rewritten by some push about 28 Dec.",
			"The hub's key lapses 19 Dec 00:00Z.",
			"The grant runs to 24 Dec.",
			"262 of the 267 have a key folder (by Tuesday morning's key list).",
		]);
	});

	it("is the bound that ends a wait", () => {
		letsEachGo([
			"30 minutes with no read, then ask.",
			"I look again in twenty minutes.",
			"No answer by 18:00Z Mon 21 Dec is read as none.",
			"If it isn't merged by 23:00Z I ask again.",
			"Leave the park off my session until 01:00Z Thu 17 Dec, then on as for any.",
			"Your session is not to park before 01:00Z Thu.",
			"One background bash that sleeps until 01:00Z Thu and ends by itself.",
			"A hold of thirty minutes, until 23:55Z.",
		]);
	});

	it("is a date said to be the person's own", () => {
		letsEachGo([
			'Joel, 20:22Z Wed 16 Dec: "have it merged by Friday".',
			"Joel asked for it by Fri 18 Dec (his words at 14:02Z), so that day stands.",
			"The person's date is Mon 21 Dec.",
		]);
	});

	it("is one inside quotation marks, which is named and not promised", () => {
		letsEachGo([
			'Your line said "at its gate by 18:00Z Thu 17 Dec"; I take the day out.',
			"From Z3U3FS, word for word: \u00abthe head is mine by 18:00Z Mon 21 Dec\u00bb.",
			"The row read \u201cdue Tue 22 Dec\u201d and now names what it waits on.",
			"The field `due: 2026-12-21` is gone, and `by Mon 21 Dec` with it.",
		]);
	});
});

describe("what a sender is told of a put-off", () => {
	it("names the words, the four things an open row is, and whose a date is", () => {
		expect(putOffSaid("mine by 18:00Z Mon 21 Dec")).toBe(
			'puts work off to a day or an hour ("mine by 18:00Z Mon 21 Dec"). A date stands only where the person passed it in, quoted as his with its time. What is open is one of four: done now; waiting on a named thing that is not the clock (a merge, a machine, a cell\'s answer, his word); handed on now, as a need put to the network or a cell started for it; or dropped, and said so. It went as written, and this is said once: where the day is your own, send a message that `supersedes` this one and names none.',
		);
	});
});
