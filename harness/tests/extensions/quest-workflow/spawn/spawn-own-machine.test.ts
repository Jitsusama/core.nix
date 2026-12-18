/**
 * A start a cloud machine can't take, as a strict one where the
 * machine declares that it starts none so, is sent to the person's own
 * machine instead, and the package holds no machine's name: the name is
 * the one its machine's config tells it. Told one, each of the three
 * lines that send work there names it. Told nothing, which is every
 * machine until its config is set, the line still sends the work to a
 * machine of the person's own and leaves its name to the spawn, so the
 * way through is never lost and no line names an empty machine. Told
 * wrongly, it says the same and why, in the reader's fixed words, so a
 * broken config doesn't read as one that says nothing.
 */
import { describe, expect, it, vi } from "vitest";
import {
	type StartOnNode,
	spawnHeld,
	startNames,
} from "../../../../extensions/quest-workflow/verbs/spawn-held.ts";
import type { StrictRoom } from "../../../../extensions/quest-workflow/verbs/spawn-room-fence.ts";
import {
	type DeclaredFence,
	FENCE_TESTS,
} from "../../../../lib/internal/fence/fence-declaration.ts";
import {
	type SettledWorkplace,
	whyUntold,
} from "../../../../lib/internal/workplace/workplace.ts";
import { fakeDriver } from "../../../lib/terminal/fakes.ts";

vi.mock("node:os", async (actual) => ({
	...(await actual<typeof import("node:os")>()),
	hostname: () => "osprey",
}));

/** A machine the node chose for a cloud need, whatever it is named. */
const CLOUD = "skiff";

/** A config that names the machine its person sits at. */
const TOLD: SettledWorkplace = { ownMachine: "tern" };

/** A config whose word of the place couldn't be read. */
const UNREAD: SettledWorkplace = { unread: { ownMachine: "shape" } };

/**
 * A machine told nothing, both ways one is: a spawn handed no place at
 * all, and one handed what a config with no such section settles to.
 */
const TOLD_NOTHING: [string, SettledWorkplace | undefined][] = [
	["the spawn is handed no place", undefined],
	["the config has no such section", {}],
];

/**
 * How a line sends work to a machine it has no name for: by its role,
 * with the machine left to whoever spawns, never the word `it`, which
 * a spawn could take for a name (council 000025, F37).
 */
const UNNAMED =
	"a machine of the person's own: name that machine as the spawn's machine, with no cloud need.";
const UNNAMED_INSTEAD =
	"a machine of the person's own instead: name that machine as the spawn's machine, with no cloud need.";

/** What a line adds where the config names none, so a reader knows a setting would. */
const NAMES_NONE =
	" Which machine that is isn't told here: this machine's package config names none, where ownMachine in its workplace section would.";

/** What a line adds where the config's word couldn't be read. */
const NOT_TOLD = ` Which machine that is isn't told here: ${whyUntold(UNREAD)}.`;

/** A node that answers every start as started. */
const starts: StartOnNode = async (one) => ({
	ok: true,
	started: {
		machine: one.machine,
		held: "183beccf",
		folder: one.folder ?? "/home/worker",
		attach: ["mycelium", "attach", "183beccf"],
	},
});

/** A cloud machine that declares it starts no session strict. */
const STARTS_NONE_STRICT: StrictRoom = {
	declared: async () => ({
		kind: "starts none",
		why: "it declares that no agent's session starts in its strict fence",
	}),
	end: async () => ({ ok: true }),
};

/**
 * What a start of `command` on a cloud machine is told, handed
 * `sandbox` and the place as `workplace` tells it: its refusal, or
 * what it says once started.
 */
async function told(
	workplace: SettledWorkplace | undefined,
	more: { sandbox?: DeclaredFence; command?: string } = {},
): Promise<string> {
	const outcome = await spawnHeld(
		{
			machine: CLOUD,
			needs: [{ kind: "cloud" }],
			...(more.sandbox ? { sandbox: more.sandbox } : {}),
			command: more.command ?? "pi",
			cwd: "/home/someone/quests/QEST-20261025-85PKB2",
			home: "/home/someone",
			questId: "QEST-20261025-85PKB2",
			layout: "tab",
			...(workplace ? { workplace } : {}),
			options: {
				platform: "linux",
				ancestry: false,
				settings: { drivers: { kitty: { path: "/bin/sh" } } },
				env: { KITTY_PANE: "1" },
				drivers: [fakeDriver("kitty")],
				dryRun: false,
			},
		},
		starts,
		async () => ({ ok: true }),
		startNames(),
		async () => ({ ok: true }),
		STARTS_NONE_STRICT,
	);
	return outcome.ok ? outcome.message : outcome.refusal;
}

describe("a strict start a cloud machine refuses", () => {
	const strict = { sandbox: "strict" } as const;

	it("is sent to the person's own machine, by the name the config tells", async () => {
		const refusal = await told(TOLD, strict);
		expect(
			refusal.endsWith(
				` ${FENCE_TESTS} Work that fails either test starts on tern: name tern as its machine, with no cloud need.`,
			),
			refusal,
		).toBe(true);
	});

	// Refused strict and told only to declare fence, work that fails a
	// test would have no way through (council 000024, F3).
	it.each(TOLD_NOTHING)(
		"is still sent to a machine of the person's own where %s",
		async (_how, nothing) => {
			const refusal = await told(nothing, strict);
			expect(
				refusal.endsWith(
					` ${FENCE_TESTS} Work that fails either test starts on ${UNNAMED}${NAMES_NONE}`,
				),
				refusal,
			).toBe(true);
		},
	);

	it("says why no machine is named where the config's word couldn't be read", async () => {
		const refusal = await told(UNREAD, strict);
		expect(
			refusal.endsWith(
				` ${FENCE_TESTS} Work that fails either test starts on ${UNNAMED}${NOT_TOLD}`,
			),
			refusal,
		).toBe(true);
	});
});

describe("a pi whose words a cloud machine can't take", () => {
	const words = { sandbox: "fence", command: 'pi "say hello"' } as const;
	const door =
		"Spawn it as pi with options a shell reads as themselves, its first words given as the spawn's note";

	it("may start on the person's own machine, by the name the config tells", async () => {
		const refusal = await told(TOLD, words);
		expect(
			refusal.endsWith(
				`${door}, or start it on tern: name tern as its machine, with no cloud need.`,
			),
			refusal,
		).toBe(true);
	});

	it.each(TOLD_NOTHING)(
		"may still start on a machine of the person's own where %s",
		async (_how, nothing) => {
			const refusal = await told(nothing, words);
			expect(
				refusal.endsWith(`${door}, or start it on ${UNNAMED}${NAMES_NONE}`),
				refusal,
			).toBe(true);
		},
	);

	it("says why no machine is named where the config's word couldn't be read", async () => {
		const refusal = await told(UNREAD, words);
		expect(
			refusal.endsWith(`${door}, or start it on ${UNNAMED}${NOT_TOLD}`),
			refusal,
		).toBe(true);
	});
});

describe("a pi started on a cloud machine that nobody declared a fence for", () => {
	const level =
		" A cloud room starts every session at its own fence level, this one too, though nobody declared it.";

	it("is told where other work starts, by the name the config tells", async () => {
		const message = await told(TOLD);
		expect(
			message.endsWith(
				`${level} Work that reads a stranger's text or holds credentials starts on tern instead: name tern as its machine, with no cloud need.`,
			),
			message,
		).toBe(true);
	});

	// The warning is the note's point: a started session that drops it
	// reads as though any work may run there (council 000024, F16).
	it.each(TOLD_NOTHING)(
		"is still told where other work starts where %s",
		async (_how, nothing) => {
			const message = await told(nothing);
			expect(
				message.endsWith(
					`${level} Work that reads a stranger's text or holds credentials starts on ${UNNAMED_INSTEAD}${NAMES_NONE}`,
				),
				message,
			).toBe(true);
		},
	);

	it("is told why no machine is named where the config's word couldn't be read", async () => {
		const message = await told(UNREAD);
		expect(
			message.endsWith(
				`${level} Work that reads a stranger's text or holds credentials starts on ${UNNAMED_INSTEAD}${NOT_TOLD}`,
			),
			message,
		).toBe(true);
	});
});
