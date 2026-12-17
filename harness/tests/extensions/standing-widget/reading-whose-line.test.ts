/**
 * A session's own reading is nobody's line. It is said only in a
 * tool's answer, under the harness's header, and these cases walk the
 * roads on which a log is read some other way than a plain pi reads
 * its own: a pi host's held log, a client's words over RPC, and
 * compaction of a tool answer that holds the block. On each, what
 * tells the person's line from the harness's reads none of theirs
 * from the block, and the reading said before is still found, so it
 * is not said again. They name no path and no system, so a run on a
 * Mac walks the same cases.
 */

import { describe, expect, it } from "vitest";
import {
	lastReadingIn,
	OWN_READING_ENTRY,
} from "../../../extensions/standing-widget/reading.ts";
import { automatedText } from "../../../lib/internal/automated.ts";
import {
	isPersonsOwnText,
	isPersonText,
	isPersonWords,
	userTextOf,
} from "../../../lib/internal/session/driven.ts";
import {
	personSpokeIn,
	personsNewestLine,
} from "../../../lib/internal/session/person-behind.ts";
import {
	type Entry,
	keptView,
} from "../../../lib/internal/session/rollover.ts";
import { personLastWroteAt } from "../../../lib/internal/session/said-line.ts";
import {
	countsMoved,
	type OwnReading,
	ownReadingSaid,
	readingLine,
} from "../../../lib/mesh/own-reading.ts";

const SESSION = "the-session";
const NOON = Date.parse("2026-12-15T12:00:00Z");

/** A quest of the person's with two things open and a landing. */
const READING: OwnReading = {
	asker: { by: "person" },
	open: 2,
	landed: { reached: 0, mergedOnly: 0, unknown: 1 },
	unanswered: ["XL4N3E"],
	waits: 0,
};

/** The block as a session is said it. */
const BLOCK = ownReadingSaid(READING);

/** The line kept of that saying. */
const LINE = (() => {
	const line = readingLine(READING, {
		session: SESSION,
		cell: "HRDLLP",
		at: NOON,
		when: "landing",
	});
	if (line === undefined) throw new Error("a time a date holds gave no line");
	return line;
})();

/** A log's entries, each under the one before, as pi chains them. */
function log(...entries: Record<string, unknown>[]): Entry[] {
	return entries.map((entry, at) => ({
		type: "message",
		...entry,
		id: `entry-${at}`,
		parentId: at === 0 ? null : `entry-${at - 1}`,
		timestamp: new Date(NOON + at * 1000).toISOString(),
	}));
}

/** Words given a session as a user's, as a prompt or a client sends them. */
const user = (content: string) => ({ message: { role: "user", content } });

/** The turn the harness started this session with, under its header. */
const STARTED = user(automatedText("a sprout's ask", "Redraw the wallpaper."));

/** The model's call that says a landing. */
const CALL = {
	message: {
		role: "assistant",
		content: [
			{
				type: "toolCall",
				id: "call-1",
				name: "standing",
				arguments: { landed: "The wallpaper is merged" },
			},
		],
	},
};

/** The tool's answer to it, its own words and then the block. */
const ANSWER = {
	message: {
		role: "toolResult",
		toolCallId: "call-1",
		toolName: "standing",
		content: [{ type: "text", text: `The strip now reads: …\n${BLOCK}` }],
		isError: false,
	},
};

/** The entry of its own log a session keeps of the saying. */
const KEPT = { type: "custom", customType: OWN_READING_ENTRY, data: LINE };

/** The model's words after it. */
const WENT_ON = {
	message: { role: "assistant", content: [{ type: "text", text: "On." }] },
};

/** A compaction whose summary quotes the block, keeping from `kept` on. */
const compactedFrom = (kept: number) => ({
	type: "compaction",
	summary: `The session said a landing and was answered:\n${BLOCK}`,
	firstKeptEntryId: `entry-${kept}`,
	tokensBefore: 90_000,
});

/** Every reader of whose line a log holds, asked of `branch` on a host. */
function personRead(branch: readonly unknown[]) {
	return {
		// A host's command line is no conversation's words, and no node is
		// asked of a hosted start: host/engine/kept-carry.ts asks it so.
		spoke: personSpokeIn(branch, [], false),
		newest: personsNewestLine(branch, [], false),
		wroteAt: personLastWroteAt(branch),
		words: branch.filter(isPersonWords).length,
	};
}

const NOBODY = {
	spoke: false,
	newest: undefined,
	wroteAt: undefined,
	words: 0,
};

describe("a session's own reading, in a log the person wrote nothing in", () => {
	it("is no line of theirs where a tool's answer holds it", () => {
		const branch = log(STARTED, CALL, ANSWER, KEPT, WENT_ON);

		expect(personRead(branch)).toEqual(NOBODY);
	});

	it("leaves a line they did write as theirs, and the newest", () => {
		const branch = log(STARTED, CALL, ANSWER, KEPT, user("ship it"));

		expect(personRead(branch)).toMatchObject({
			spoke: true,
			newest: "ship it",
			words: 1,
		});
	});
});

describe("a session's own reading, on a pi host's held log", () => {
	// A host holds a compacted conversation's log in part: what a roll
	// would keep (lib/internal/session/rollover.ts keptView).
	const branch = log(STARTED, CALL, ANSWER, KEPT, WENT_ON, compactedFrom(4));
	const held = keptView(branch, new Set())?.entries ?? [];

	it("is left out of what the host holds with the answer that said it", () => {
		expect(held.map((entry) => entry.id)).toEqual([
			"entry-3",
			"entry-4",
			"entry-5",
		]);
	});

	it("is no line of the person's in what the host holds, nor in the whole log its record speaks for", () => {
		expect([personRead(held), personRead(branch)]).toEqual([NOBODY, NOBODY]);
	});

	it("is still found as the reading said before, so the same counts are not said again", () => {
		const before = lastReadingIn(held, SESSION);

		expect(before).toEqual(LINE);
		expect(countsMoved(before, LINE), "a count moved").toBe(false);
	});
});

describe("a session's own reading, as a client's words over RPC", () => {
	it("is the harness's where a client sends the block back as it was said", () => {
		const sent = log(STARTED, user(BLOCK));

		expect(
			[isPersonText, isPersonsOwnText].map((reads) => reads(BLOCK)),
		).toEqual([false, false]);
		expect(personRead(sent)).toEqual(NOBODY);
	});

	it("stays the person's where they wrote words of their own before it", () => {
		const quoted = `What is this?\n${BLOCK}`;

		expect(isPersonsOwnText(quoted), "their own words").toBe(true);
		expect(personRead(log(STARTED, user(quoted))).newest).toBe(quoted);
	});
});

describe("a session's own reading, after compaction of the answer that held it", () => {
	const branch = log(
		STARTED,
		CALL,
		ANSWER,
		KEPT,
		WENT_ON,
		compactedFrom(4),
		WENT_ON,
	);

	it("is no line of the person's where the summary quotes the block", () => {
		expect(personRead(branch)).toEqual(NOBODY);
	});

	it("is no user's words as pi hands the summary to a model", () => {
		const handed = {
			type: "message",
			message: {
				role: "compactionSummary",
				summary: `The session said a landing and was answered:\n${BLOCK}`,
				timestamp: NOON,
			},
		};

		expect(userTextOf(handed)).toBeUndefined();
		expect(isPersonWords(handed), "a person's words").toBe(false);
	});

	it("is still found as the reading said before, in the whole log and in what a roll keeps of it", () => {
		const rolled = keptView(branch, new Set())?.entries ?? [];

		expect([
			lastReadingIn(branch, SESSION),
			lastReadingIn(rolled, SESSION),
		]).toEqual([LINE, LINE]);
	});
});
