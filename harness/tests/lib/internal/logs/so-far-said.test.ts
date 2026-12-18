import {
	mkdtempSync,
	readdirSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	dropSoFar,
	FOLLOWED_FOR_MS,
	followedUntil,
	soFarFile,
	writeSoFar,
} from "../../../../lib/internal/logs/so-far.ts";
import {
	MARK_EVERY_MS,
	STALE_AFTER_MS,
	sayingSoFar,
	type WritingLine,
} from "../../../../lib/internal/logs/so-far-said.ts";

const BEGAN = Date.parse("2026-12-09T10:00:00.000Z");

let folder: string;
let log: string;
let now: number;
let said: WritingLine[];

const say = (line: WritingLine): void => {
	said.push(line);
};

/** The session writes its message as far as `text`, at the clock's time. */
function wrote(text: string, more: object = {}): void {
	writeSoFar(log, { at: new Date(now).toISOString(), text, ...more });
	utimesSync(soFarFile(log), now / 1000, now / 1000);
}

/** A model's message as its entry lands in the log, at the clock's time. */
const landing = () => ({
	type: "message",
	id: "e2",
	timestamp: new Date(now).toISOString(),
	message: { role: "assistant" },
});

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "so-far-said-"));
	log = join(folder, "2026-12-09T10-00-00-000Z_s1.jsonl");
	writeFileSync(log, "{}\n");
	now = BEGAN;
	said = [];
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

describe("a follower of a log", () => {
	it("lays its mark beside the log while it follows, and lifts it as it leaves", () => {
		const following = sayingSoFar(
			() => log,
			() => now,
		);

		following.look(say);
		expect(followedUntil(log)).toBe(BEGAN + FOLLOWED_FOR_MS);
		now += MARK_EVERY_MS - 1;
		following.look(say);
		expect(followedUntil(log)).toBe(BEGAN + FOLLOWED_FOR_MS);
		now += 1;
		following.look(say);
		expect(followedUntil(log)).toBe(BEGAN + MARK_EVERY_MS + FOLLOWED_FOR_MS);

		following.leave();

		expect(readdirSync(folder)).toEqual(["2026-12-09T10-00-00-000Z_s1.jsonl"]);
		expect(said).toEqual([]);
	});

	it("lays no mark and says nothing while no log is written", () => {
		const following = sayingSoFar(
			() => undefined,
			() => now,
		);

		following.look(say);
		following.leave();

		expect(said).toEqual([]);
	});

	it("says the message so far whole each time it grew, and not again while it stands", () => {
		const following = sayingSoFar(
			() => log,
			() => now,
		);
		wrote("It");
		following.look(say);
		following.look(say);
		now += 1000;
		wrote("It ran.", { thinking: "Weigh it.", tool: "bash", cut: true });
		following.look(say);
		// Touched and not written again: nothing new to say.
		now += 1000;
		utimesSync(soFarFile(log), now / 1000, now / 1000);
		following.look(say);

		expect(said).toEqual([
			{ type: "writing", at: new Date(BEGAN).toISOString(), text: "It" },
			{
				type: "writing",
				at: new Date(BEGAN + 1000).toISOString(),
				text: "It ran.",
				thinking: "Weigh it.",
				tool: "bash",
				cut: true,
			},
		]);
	});

	it("says it gone just before the model's message lands as an entry, and once", () => {
		const following = sayingSoFar(
			() => log,
			() => now,
		);
		wrote("It ran.");
		following.look(say);
		now += 400;

		following.landed(landing(), say);
		// The session has yet to take its file away: it is the landed one's.
		following.look(say);
		following.landed(landing(), say);

		expect(said.slice(1)).toEqual([
			{ type: "writing", at: new Date(now).toISOString(), gone: true },
		]);
	});

	it("says no gone for an entry that is no model's message, and none before a writing", () => {
		const following = sayingSoFar(
			() => log,
			() => now,
		);
		following.landed(landing(), say);
		now += 1000;
		wrote("It");
		following.look(say);

		following.landed(
			{ type: "message", id: "e3", message: { role: "toolResult" } },
			say,
		);
		following.landed({ type: "custom_message", id: "e4" }, say);
		following.look(say);

		expect(said).toEqual([
			{ type: "writing", at: new Date(now).toISOString(), text: "It" },
		]);
	});

	it("says the next message anew, whole, once one landed", () => {
		const following = sayingSoFar(
			() => log,
			() => now,
		);
		wrote("It ran.");
		following.look(say);
		now += 400;
		following.landed(landing(), say);
		now += 600;
		wrote("Next");

		following.look(say);

		expect(said.at(-1)).toEqual({
			type: "writing",
			at: new Date(now).toISOString(),
			text: "Next",
		});
	});

	it("says it gone when the session takes its file away, as a stopped run does", () => {
		const following = sayingSoFar(
			() => log,
			() => now,
		);
		wrote("It");
		following.look(say);
		now += 250;

		dropSoFar(log);
		following.look(say);
		following.look(say);

		expect(said.slice(1)).toEqual([
			{ type: "writing", at: new Date(now).toISOString(), gone: true },
		]);
	});

	it("says a file no session touched for its time gone, as one a crash left", () => {
		const following = sayingSoFar(
			() => log,
			() => now,
		);
		wrote("It");
		following.look(say);
		now += STALE_AFTER_MS - 1;
		following.look(say);
		expect(said).toHaveLength(1);

		now += 1;
		following.look(say);

		expect(said.slice(1)).toEqual([
			{ type: "writing", at: new Date(now).toISOString(), gone: true },
		]);
	});

	it("never says a file left before it began: a stale one, or one older than a model's message said", () => {
		wrote("Left by a crash");
		now += STALE_AFTER_MS;
		const late = sayingSoFar(
			() => log,
			() => now,
		);
		late.look(say);

		wrote("Left a moment ago");
		now += 100;
		const behind = sayingSoFar(
			() => log,
			() => now,
		);
		behind.landed(landing(), say);
		behind.look(say);

		expect(said).toEqual([]);
	});

	it("says a message so far to a follower that joins mid-reply", () => {
		wrote("It ran so");
		now += 300;
		const following = sayingSoFar(
			() => log,
			() => now,
		);
		following.landed(
			{ ...landing(), timestamp: new Date(BEGAN - 5000).toISOString() },
			say,
		);

		following.look(say);

		expect(said).toEqual([
			{
				type: "writing",
				at: new Date(BEGAN).toISOString(),
				text: "It ran so",
			},
		]);
	});
});
