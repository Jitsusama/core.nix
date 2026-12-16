/**
 * Whether the answer to a spawn says a session was started, and by
 * which id, read from what the tool was asked and what it answered.
 */

import { describe, expect, it } from "vitest";
import {
	REACHED,
	spawnStarted,
} from "../../../../../lib/internal/quest/sessions/spawn-started.ts";

const SESSION = "01a27bec-3d7e-72e1-81bf-9175ebc7346f";

/** What was asked and answered where nothing was started, and why. */
const NO_START: readonly (readonly [string, unknown, unknown])[] = [
	["another of the tool's actions", { action: "show" }, { ok: true }],
	[
		"a dry run",
		{ action: "spawn", dryRun: true },
		{ ok: true, how: "host", host: "background" },
	],
	["a refusal", { action: "spawn" }, { ok: false, guidance: "no" }],
	[
		"a held start only planned, which says no way it began",
		{ action: "spawn" },
		{ ok: true, machine: "kestrel", command: "pi" },
	],
	...[...REACHED].map(
		(how) =>
			[
				`a session only reached (${how})`,
				{ action: "spawn" },
				{ ok: true, how, sessionId: SESSION },
			] as const,
	),
	[
		"a session opened again on its own log",
		{ action: "spawn" },
		{ ok: true, how: "launcher", sessionId: SESSION, fresh: false },
	],
	[
		"a session resumed",
		{ action: "spawn" },
		{ ok: true, how: "tmux", resumedSessionId: SESSION, firstWordsKey: "k" },
	],
	[
		"a session the host adopted",
		{ action: "spawn" },
		{ ok: true, how: "host", sessionId: SESSION, adopted: true },
	],
	[
		"a session the host already held",
		{ action: "spawn" },
		{ ok: true, how: "host", sessionId: SESSION, adopted: false },
	],
	[
		"a command that is no pi, which leaves no id",
		{ action: "spawn" },
		{ ok: true, how: "tmux", command: "htop" },
	],
	["nothing", undefined, undefined],
];

describe("a spawn's answer", () => {
	it.each([
		[
			"a session the host opened",
			"spawn",
			{ ok: true, how: "host", host: "background", sessionId: SESSION },
			SESSION,
		],
		[
			"a session the host is still opening",
			"spawn",
			{ ok: true, how: "host", sessionId: SESSION, loading: true },
			SESSION,
		],
		[
			"a session another machine holds",
			"spawn",
			{ ok: true, how: "held", machine: "kestrel", held: "ab12cd34" },
			"ab12cd34",
		],
		[
			"a session handed to the launcher",
			"spawn-window",
			{ ok: true, how: "launcher", sessionId: SESSION, fresh: true },
			SESSION,
		],
		[
			"a session opened in a terminal, by the key its first words wait under",
			"spawn-tab",
			{ ok: true, how: "tmux", firstWordsKey: "words-1" },
			"words-1",
		],
	])("says %s was started", (_what, action, details, id) => {
		expect(spawnStarted({ action }, details)).toEqual({ id });
	});

	it.each(NO_START)(
		"says nothing was started by %s",
		(_what, input, details) => {
			expect(spawnStarted(input, details)).toBeUndefined();
		},
	);
});
