import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	pendingWords,
	sayFirstWords,
} from "../../../../extensions/quest-workflow/lifecycle.ts";
import {
	automatedText,
	START_WORDS_REASON,
} from "../../../../lib/internal/automated.ts";
import {
	FIRST_TEXT_VARIABLE,
	FIRST_WORDS_VARIABLE,
	leaveFirstWords,
	spawnedWords,
} from "../../../../lib/internal/quest/sessions/first-words.ts";
import { isPersonWords } from "../../../../lib/internal/session/driven.ts";
import { personSpokeIn } from "../../../../lib/internal/session/person-behind.ts";

let dir: string;
let said: { text: string; options: unknown }[];
let pi: ExtensionAPI;
let idle: boolean;
const ctx = { isIdle: () => idle } as unknown as ExtensionContext;
const settled = () => new Promise((done) => setImmediate(done));
/** Words a start left bare, as the session says them. */
const asItsStarts = (words: string) => automatedText(START_WORDS_REASON, words);
/** Take the words as session_start does, and send them as start's end does. */
const sayAtStartsEnd = (
	sessionId: string,
	pending = () => false,
): (() => void) | undefined => {
	const send = sayFirstWords(pi, ctx, sessionId, pending, dir);
	send?.();
	return send;
};
/**
 * Whether a log holding only `text`, said as a user's, has a line of
 * the person's, read as where no node can be asked: with one to ask,
 * a log's first line is left out whatever it says.
 */
const readsAsTheirs = (text: string | undefined): boolean =>
	personSpokeIn(
		[{ type: "message", message: { role: "user", content: text ?? "" } }],
		[],
		false,
	);
/** The record a session leaves of taking the words under `key`. */
const takenRecord = (key: string): unknown =>
	JSON.parse(readFileSync(join(dir, `${key}.taken`), "utf8"));

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "first-words-start-"));
	said = [];
	idle = true;
	pi = {
		sendUserMessage: (text: string, options?: unknown) => {
			said.push({ text, options });
		},
	} as unknown as ExtensionAPI;
	delete process.env[FIRST_WORDS_VARIABLE];
	delete process.env[FIRST_TEXT_VARIABLE];
});
afterEach(() => {
	delete process.env[FIRST_WORDS_VARIABLE];
	delete process.env[FIRST_TEXT_VARIABLE];
	rmSync(dir, { recursive: true, force: true });
});

describe("a session a spawn started", () => {
	it("sets to work by itself, with the words the spawn left for it", async () => {
		leaveFirstWords("019a-spawned", "carry on with QEST-1", dir);
		sayAtStartsEnd("019a-spawned");
		expect(said).toEqual([
			{ text: asItsStarts("carry on with QEST-1"), options: undefined },
		]);
		// Only the record that it took them, for its spawner to look at.
		expect(readdirSync(dir)).toEqual(["019a-spawned.taken"]);
		expect(takenRecord("019a-spawned")).toMatchObject({
			sessionId: "019a-spawned",
			said: true,
		});
	});

	it("takes the words its environment names, once", async () => {
		leaveFirstWords("token-1", "carry on", dir);
		process.env[FIRST_WORDS_VARIABLE] = "token-1";
		sayAtStartsEnd("019a-other");
		expect(sayAtStartsEnd("019a-other")).toBeUndefined();
		expect(said.map((one) => one.text)).toEqual([asItsStarts("carry on")]);
		expect(process.env[FIRST_WORDS_VARIABLE]).toBeUndefined();
	});

	it("says nothing more when its command line gave pi a first prompt", async () => {
		leaveFirstWords("019a-told", "carry on", dir);
		expect(sayAtStartsEnd("019a-told", () => true)).toBeUndefined();
		expect(said).toEqual([]);
		expect(readdirSync(dir)).toEqual(["019a-told.taken"]);
		expect(takenRecord("019a-told")).toMatchObject({ said: false });
	});

	it("follows a run already under way rather than cutting into it", async () => {
		idle = false;
		leaveFirstWords("019a-busy", "carry on", dir);
		sayAtStartsEnd("019a-busy");
		expect(said).toEqual([
			{ text: asItsStarts("carry on"), options: { deliverAs: "followUp" } },
		]);
	});

	it("says words settled at start over the node's, still taking the node's file", async () => {
		leaveFirstWords("019a-sprout", "the node's prose", dir);
		pendingWords(ctx).hints = { firstWords: "quest QEST-1 is made" };
		sayAtStartsEnd("019a-sprout");
		expect(said.map((one) => one.text)).toEqual(["quest QEST-1 is made"]);
		expect(readdirSync(dir)).toEqual(["019a-sprout.taken"]);
		expect(takenRecord("019a-sprout")).toMatchObject({ said: true });
	});

	it("says nothing on a hushed start, recording no turn said", async () => {
		leaveFirstWords("019a-hushed", "the node's prose", dir);
		pendingWords(ctx).hints = { firstWords: "" };
		expect(sayAtStartsEnd("019a-hushed")).toBeUndefined();
		expect(said).toEqual([]);
		expect(readdirSync(dir)).toEqual(["019a-hushed.taken"]);
		expect(takenRecord("019a-hushed")).toMatchObject({ said: false });
	});

	// Words a start's file holds under a header go out as they were
	// left. Words settled in the hints may be a host's, which the person
	// may have typed: this send marks none of those, so it never says
	// his are no one's.
	it("says words as they were left, marked by whoever wrote them or not", async () => {
		const words = spawnedWords("QEST-1");
		leaveFirstWords("019a-spawned-quest", words, dir);
		sayAtStartsEnd("019a-spawned-quest");
		pendingWords(ctx).hints = { firstWords: "fix the rows, as I typed" };
		sayAtStartsEnd("019a-typed");
		expect(said.map((one) => one.text)).toEqual([
			words,
			"fix the rows, as I typed",
		]);
		const entry = {
			type: "message",
			message: { role: "user", content: said[1]?.text },
		};
		expect(isPersonWords(entry), "typed words stay his").toBe(true);
	});

	// A node hands the session it starts its own prose, in the variable
	// and under no header. Said as it came, it stood in the log as a
	// line the person typed, and a session an agent started was let post
	// in their name.
	it("says the prose its node handed it as no line of the person's", async () => {
		const prose =
			'The cell CELL42 sprouted this session from its words: "review it".';
		process.env[FIRST_TEXT_VARIABLE] = prose;
		sayAtStartsEnd("019a-node");

		expect(said[0]?.text).toContain(prose);
		expect(readsAsTheirs(said[0]?.text), "a start's prose read as typed").toBe(
			false,
		);
	});

	it("says bare words a start left in its file as no line of the person's", async () => {
		leaveFirstWords("019a-bare", "review the change", dir);
		sayAtStartsEnd("019a-bare");

		expect(said[0]?.text).toContain("review the change");
		expect(readsAsTheirs(said[0]?.text), "a start's words read as typed").toBe(
			false,
		);
	});

	it("says nothing when no spawn left it words", async () => {
		expect(sayAtStartsEnd("019a-plain")).toBeUndefined();
		expect(said).toEqual([]);
	});

	// pi awaits each extension's session_start in turn; words sent on the
	// loop's next turn went out while later handlers still settled the
	// tool set, which was then declared a second time after turn one.
	it("says nothing by itself while start is still under way", async () => {
		leaveFirstWords("019a-early", "carry on", dir);
		const send = sayFirstWords(pi, ctx, "019a-early", () => false, dir);
		await settled();
		// Proving nothing is sent by itself: a send put off to a later tick
		// would have gone by now.
		await new Promise((done) => setTimeout(done, 5));
		expect(said).toEqual([]);
		send?.();
		expect(said.map((one) => one.text)).toEqual([asItsStarts("carry on")]);
	});
});
