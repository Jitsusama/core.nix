/**
 * Whether the answer to a spawn says a session was started, and by
 * which id, read from what the tool was asked and what it answered.
 * Each answer has the shape its road gives (extensions/quest-workflow/
 * verbs/: session.ts, spawn-host.ts, spawn-held.ts), and each one that
 * is no start names a session all the same, so only the guard its row
 * is about turns it away.
 */

import { describe, expect, it } from "vitest";
import {
	REACHED,
	spawnStarted,
} from "../../../../../lib/internal/quest/sessions/spawn-started.ts";

const SESSION = "01a27bec-3d7e-72e1-81bf-9175ebc7346f";

/** A host's answer for a session it opened. */
const OPENED = {
	ok: true,
	how: "host",
	host: "background",
	sessionId: SESSION,
};

/** A terminal's answer for a pi it typed, whose first words wait. */
const TYPED = {
	ok: true,
	how: "typed",
	command: "pi",
	firstWordsKey: "words-1",
};

/** What was asked and answered where a session was started, and its id. */
const STARTS: readonly (readonly [string, string, object, object])[] = [
	["a session the host opened", "spawn", OPENED, { id: SESSION }],
	// The word the tool says since it took the mycelium's.
	["a session inoculated onto a hypha", "inoculate", OPENED, { id: SESSION }],
	[
		"a session the host is still opening",
		"spawn",
		{ ...OPENED, loading: true },
		{ id: SESSION },
	],
	// Named by what holds it there, though it is given a session's id
	// too, and its command says that id as a fresh one's does.
	[
		"a session another machine holds, by the id that holds it there",
		"spawn",
		{
			ok: true,
			how: "held",
			machine: "kestrel",
			held: "ab12cd34",
			sessionId: SESSION,
			command: `pi --session-id ${SESSION}`,
		},
		{ id: "ab12cd34", machine: "kestrel" },
	],
	[
		"a session handed to the launcher",
		"spawn-window",
		{ ok: true, how: "launcher", sessionId: SESSION, fresh: true },
		{ id: SESSION },
	],
	[
		"a pi typed into a terminal, by the key its first words wait under",
		"spawn-tab",
		TYPED,
		{ id: "words-1" },
	],
	[
		"a pi handed to a terminal",
		"spawn-pane",
		{ ...TYPED, how: "handed" },
		{ id: "words-1" },
	],
];

/** What was asked and answered where nothing was started, and why. */
const NO_START: readonly (readonly [string, unknown, unknown])[] = [
	["another of the tool's actions", { action: "show" }, OPENED],
	["a hypha germinated", { action: "germinate" }, OPENED],
	["a dry run", { action: "spawn", dryRun: true }, OPENED],
	["a refusal", { action: "spawn" }, { ...OPENED, ok: false }],
	[
		"a held start only planned, which says no way it began",
		{ action: "spawn" },
		{ ok: true, machine: "kestrel", held: "ab12cd34", command: "pi" },
	],
	...[...REACHED].map(
		(how) =>
			[
				`a session only reached (${how})`,
				{ action: "spawn" },
				{ ...OPENED, how },
			] as const,
	),
	[
		"a command only printed for the person to run",
		{ action: "spawn" },
		{ ...TYPED, how: "printed" },
	],
	[
		"a terminal only planned",
		{ action: "spawn" },
		{ ...TYPED, how: "planned" },
	],
	[
		"a session opened again on its own log",
		{ action: "spawn" },
		{ ok: true, how: "launcher", sessionId: SESSION, fresh: false },
	],
	[
		"a session the spawn chose to resume",
		{ action: "spawn" },
		{ ...TYPED, resumedSessionId: SESSION },
	],
	[
		"a restart by a command of the caller's own, typed",
		{ action: "spawn", command: `pi --session ${SESSION} --model m` },
		{ ...TYPED, command: `pi --session ${SESSION} --model m` },
	],
	[
		"a restart by a log's path, held on another machine",
		{ action: "spawn" },
		{
			ok: true,
			how: "held",
			held: "ab12cd34",
			command: `env A=b pi --session="/logs/${SESSION}.jsonl"`,
		},
	],
	[
		"a pi told to continue its last session",
		{ action: "spawn", command: "pi -c" },
		TYPED,
	],
	[
		"a session the host adopted",
		{ action: "spawn" },
		{ ...OPENED, adopted: true },
	],
	[
		"a session the host already held",
		{ action: "spawn" },
		{ ...OPENED, adopted: false },
	],
	[
		"a command that is no pi, which leaves no id",
		{ action: "spawn" },
		{ ok: true, how: "typed", command: "htop" },
	],
	["nothing", undefined, undefined],
];

describe("a spawn's answer", () => {
	it.each(STARTS)("says %s was started", (_what, action, details, began) => {
		expect(spawnStarted({ action }, details)).toEqual(began);
	});

	it.each(NO_START)(
		"says nothing was started by %s",
		(_what, input, details) => {
			expect(spawnStarted(input, details)).toBeUndefined();
		},
	);
});
