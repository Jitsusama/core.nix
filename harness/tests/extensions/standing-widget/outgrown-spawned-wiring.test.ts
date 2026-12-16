/**
 * The cells a session starts by inoculating a session onto a hypha,
 * which the tool called a spawn, driven through pi's events: each
 * kept beside the telling it came after as a sprout's is, saying its
 * tool, and none kept for a session only reached.
 */

import { describe, expect, it, vi } from "vitest";
import { OWN_SPLIT_ENTRY } from "../../../extensions/standing-widget/outgrown.ts";
import {
	compacted,
	compactedAgain,
	HOUR,
	loaded,
	NOON,
	recorded,
	SESSION,
	useOutgrownWorld,
} from "./outgrown-session.ts";

useOutgrownWorld();

describe("a cell a session starts with a spawn", () => {
	// On his laptop a piece of a hypha's own goes by a spawn: on 16
	// December 2026 a session there spawned twice after it was told,
	// and the record said it had started nothing.
	it("is kept where a spawn started it, saying so, and counted with the ones it sprouted", async () => {
		const session = loaded();
		await compacted(session, 3);
		await session.stands();
		await session.sprouts({
			sprouted: { machine: "kestrel", held: "ab12cd34" },
		});
		vi.setSystemTime(NOON + 90_000);

		await session.spawns(
			{ action: "inoculate" },
			{ ok: true, how: "host", host: "background", sessionId: "a-session" },
		);

		const line = {
			kind: "split",
			session: SESSION,
			cell: "YDS9X3",
			at: "2026-12-16T12:01:30.000Z",
			told_at: "2026-12-16T12:00:00.000Z",
			held: "a-session",
			by: "spawn",
		};
		expect([recorded()[2], session.kept(OWN_SPLIT_ENTRY)[1]]).toEqual([
			line,
			line,
		]);
		await compactedAgain(session, NOON + HOUR);
		expect((await session.stands())?.split("\n")[4]).toBe(
			"Cells this session started in the last day: 2.",
		);
	});

	// The tool was `quest` and its act `spawn` until it took the
	// mycelium's words, and a call may still say either.
	it.each([
		["hypha", "spawn"],
		["quest", "inoculate"],
		["quest", "spawn-tab"],
	])(
		"is kept where the tool was called %s and asked to %s",
		async (tool, action) => {
			const session = loaded();

			await session.spawns(
				{ action },
				{ ok: true, how: "host", sessionId: "a-session" },
				tool,
			);

			expect(recorded()).toEqual([
				expect.objectContaining({ held: "a-session", by: "spawn" }),
			]);
		},
	);

	it("is not kept where another tool's answer has a spawn's shape", async () => {
		const session = loaded();

		await session.spawns(
			{ action: "inoculate" },
			{ ok: true, how: "host", sessionId: "a-session" },
			"work",
		);

		expect(recorded()).toEqual([]);
	});

	it("is not kept where a spawn only reached a session that runs", async () => {
		const session = loaded();

		await session.spawns(
			{ action: "spawn" },
			{ ok: true, how: "hosted", sessionId: "a-session" },
		);

		expect([recorded(), session.kept(OWN_SPLIT_ENTRY)]).toEqual([[], []]);
	});

	// As a sprout's: the start is kept, and of where it began only
	// what is shaped as a name.
	it("keeps of a spawn's start only what is shaped as a name", async () => {
		const session = loaded();
		const held = { ok: true, how: "held", machine: "kestrel", held: "ab12" };

		await session.spawns({ action: "spawn" }, held);
		await session.spawns({ action: "spawn" }, { ...held, held: "a\nb" });
		await session.spawns({ action: "spawn" }, { ...held, machine: "k\nb" });

		const split = {
			kind: "split",
			session: SESSION,
			cell: "YDS9X3",
			at: "2026-12-16T12:00:00.000Z",
			told_at: null,
			by: "spawn",
		};
		expect(recorded()).toEqual([
			{ ...split, machine: "kestrel", held: "ab12" },
			{ ...split, machine: "kestrel" },
			{ ...split, held: "ab12" },
		]);
	});
});
