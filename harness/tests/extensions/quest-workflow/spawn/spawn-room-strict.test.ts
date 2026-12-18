/**
 * A pi a spawn starts strict on a cloud room starts only where the
 * room's node declares that it starts a session so, and stands only
 * where that node then says its hold began so: one that began in any
 * other fence is ended, and one whose start drew no answer is never
 * said as started (lib/internal/room/strict-fence.ts). A room once
 * started no session strict, so every such spawn was refused before
 * its node was asked.
 */
import { describe, expect, it, vi } from "vitest";
import {
	spawnHeld,
	startNames,
} from "../../../../extensions/quest-workflow/verbs/spawn-held.ts";
import type {
	FenceDeclaration,
	FenceKind,
} from "../../../../lib/internal/fence/fence-declaration.ts";
import { roomLaneFor } from "../../../../lib/internal/room/lane.ts";
import type { StrictRoom } from "../../../../lib/internal/room/strict-fence.ts";
import type {
	HoldEnded,
	StrictDeclared,
} from "../../../../lib/mesh/strict-start.ts";
import { useUnlikeSaid } from "../../../support/unlike-said.ts";
import {
	lane,
	making,
	named,
	ONCE,
	QUEST,
	ROOM,
	room,
	sharing,
} from "../support/room-lane.ts";

vi.mock("node:os", async (actual) => ({
	...(await actual<typeof import("node:os")>()),
	hostname: () => "osprey",
}));

/** The refusals said for a node to count, in each test. */
const unlikeSaid = useUnlikeSaid();

/**
 * What a room's node says of its strict fence: `declared` of the
 * machine asked after, and `ended` to each hold it is asked to end,
 * keeping both asks.
 */
function saying(
	declared: StrictDeclared = { kind: "starts" },
	ended: HoldEnded = { ok: true },
) {
	const after: string[] = [];
	const ends: string[] = [];
	const strict: StrictRoom = {
		declared: async (machine) => {
			after.push(machine);
			return declared;
		},
		end: async (held) => {
			ends.push(held);
			return ended;
		},
	};
	return { after, ends, strict };
}

/**
 * How every refusal of a strict start ends, for a spawn handed no
 * place: the way on a session can take where the fence can't be
 * declared (spawn-own-machine.test.ts holds each way it is said).
 */
const WAY_ON =
	"Work that fails either test starts on a machine of the person's own: name that machine as the spawn's machine, with no cloud need. Which machine that is isn't told here: this machine's package config names none, where ownMachine in its workplace section would.";

// A room once started no session strict: handed strict it ended the
// session as it began, after its start answered as started, or started
// it at fence, so every strict pi was refused here. A room now starts
// one strict, and says so: a room that can't declares it, and its node
// says the fence each hold began in.
describe("a pi that starts strict on a cloud room", () => {
	const STRICT: FenceDeclaration = { kind: "strict", from: "spawn" };

	it("starts where the room declares it starts a session strict, and says the fence it began in", async () => {
		const { asked, start } = room("strict");
		const { after, ends, strict } = saying();
		const { made, make } = making();
		const outcome = await spawnHeld(
			lane({ sandbox: "strict", fence: STRICT }),
			start,
			sharing().share,
			named(),
			make,
			strict,
		);
		expect(outcome.ok, "it started").toBe(true);
		expect(after, "the room's declaration was read").toEqual([ROOM]);
		expect(asked[0]?.fence, "its node is told strict").toEqual(STRICT);
		expect(asked[0]?.command).toEqual([
			"env",
			`QUEST_WORKFLOW_AUTOLOAD_ID=${QUEST}`,
			"PI_SANDBOX=strict",
			"pi",
		]);
		expect(made, "it is a lane, with a folder of its own").toEqual([
			[ROOM, roomLaneFor(QUEST, ONCE)],
		]);
		expect(outcome.ok && outcome.message).toContain(
			`${ROOM}'s node says its hold began in the strict fence.`,
		);
		expect(outcome.ok && outcome.details.began).toBe("strict");
		expect(ends, "its hold stands").toEqual([]);
		expect(unlikeSaid(), "nothing was refused").toEqual([]);
	});

	// A strict spawner's child is handed strict while its claim settles
	// to less (spawn-stage.ts), and a room's launcher starts a session
	// at the fence its node was told, whatever its words say: told less,
	// it would start looser than it was handed.
	it.each<[string, FenceDeclaration | undefined]>([
		["claims none", { kind: "none", from: "default" }],
		["claims the fence", { kind: "fence", from: "spawn" }],
		["claims nothing", undefined],
	])(
		"tells the room's node strict for one handed strict that %s",
		async (_how, fence) => {
			const { asked, start } = room("strict");
			const outcome = await spawnHeld(
				lane({ sandbox: "strict", ...(fence ? { fence } : {}) }),
				start,
				sharing().share,
				named(),
				making().make,
				saying().strict,
			);
			expect(outcome.ok, "it started").toBe(true);
			expect(asked[0]?.fence).toEqual({ kind: "strict", from: "default" });
		},
	);

	it.each<[string, StrictDeclared, string]>([
		[
			"the room declares that it starts none",
			{
				kind: "starts none",
				why: "it declares that no agent's session starts in its strict fence",
			},
			`${ROOM} starts no session strict: it declares that no agent's session starts in its strict fence. Nothing was started or shared.`,
		],
		[
			"what the room declares can't be known",
			{ kind: "unknown", why: "no mycelium node answered what it declares" },
			`${ROOM} can't be known to start a session strict: no mycelium node answered what it declares. Nothing was started or shared, since a session never starts looser than it was declared.`,
		],
	])(
		"is refused before anything is shared or asked where %s",
		async (_how, declared, opens) => {
			const { asked, start } = room("strict");
			const { shared, share } = sharing();
			const { made, make } = making();
			const outcome = await spawnHeld(
				lane({ sandbox: "strict" }),
				start,
				share,
				named(),
				make,
				saying(declared).strict,
			);
			expect(outcome.ok, "it is refused").toBe(false);
			const refusal = outcome.ok ? "" : outcome.refusal;
			expect(refusal.startsWith(opens), refusal).toBe(true);
			expect(refusal, "it names the fence that may be declared").toContain(
				'This one would start strict: it was declared so, or nothing was declared and its spawner is strict. Declare fence: "fence" on the spawn, or on its hypha with need-add.',
			);
			expect(refusal, "it repeats the two tests").toContain(
				"(1) it needs none of the credentials of the person's own machine",
			);
			expect(refusal.endsWith(WAY_ON), refusal).toBe(true);
			expect(asked, "the room's node is asked for no start").toEqual([]);
			expect(shared, "no quest is shared").toEqual([]);
			expect(made, "no folder is made").toEqual([]);
			expect(unlikeSaid(), "a refusal only a room makes").toEqual([
				"harness:spawn",
			]);
		},
	);

	// The fault this holds off: a session answered as started that runs
	// looser than it was declared, or in a fence nobody can say.
	it.each<[string, FenceKind | undefined, string]>([
		["the agent fence", "fence", "in the agent fence"],
		["no fence", "none", "in no fence"],
		[
			"a fence its node doesn't say",
			undefined,
			"in a fence its node didn't say, as a node from before that word leaves it",
		],
	])(
		"is ended where its hold began in %s, and the answer says so",
		async (_how, began, said) => {
			const { asked, start } = room(began);
			const { ends, strict } = saying();
			const outcome = await spawnHeld(
				lane({ sandbox: "strict" }),
				start,
				sharing().share,
				named(),
				making().make,
				strict,
			);
			expect(asked, "it was started").toHaveLength(1);
			expect(ends, "its hold was ended").toEqual(["183beccf"]);
			expect(outcome.ok, "it is no start").toBe(false);
			const refusal = outcome.ok ? "" : outcome.refusal;
			expect(
				refusal.startsWith(
					`${ROOM} began this session's hold ${said}, not strict as it was declared, so its hold 183beccf was ended and no session of it runs there.`,
				),
				refusal,
			).toBe(true);
			expect(refusal.endsWith(WAY_ON), refusal).toBe(true);
		},
	);

	it("says how to end a hold that began looser and couldn't be ended", async () => {
		const outcome = await spawnHeld(
			lane({ sandbox: "strict" }),
			room("fence").start,
			sharing().share,
			named(),
			making().make,
			saying(undefined, { ok: false, reason: "no mycelium node answered" })
				.strict,
		);
		expect(!outcome.ok && outcome.refusal).toContain(
			`${ROOM} began this session's hold in the agent fence, not strict as it was declared, and its hold 183beccf couldn't be ended (no mycelium node answered), so it runs there until it is ended: mycelium holds '183beccf' end.`,
		);
	});

	// A start that drew no answer names no hold, so none can be ended
	// and none is known strict: it is never said as started, and its
	// fence is read back by the ask its kept name answers.
	it.each<[string, { reason: string; mayLand?: true }]>([
		[
			"no answer inside the bound",
			{
				reason: "the node took the ask and answered nothing within 120 s",
				mayLand: true,
			},
		],
		[
			"an answer this harness can't read",
			{ reason: "the node answered what this harness can't read" },
		],
	])(
		"is no start where its start drew %s, and says its fence is unread and how it is read",
		async (_how, silent) => {
			const { ends, strict } = saying();
			const outcome = await spawnHeld(
				lane({ sandbox: "strict" }),
				async () => ({ ok: false, ...silent }),
				sharing().share,
				named(),
				making().make,
				strict,
			);
			expect(outcome.ok, "it is no start").toBe(false);
			const refusal = outcome.ok ? "" : outcome.refusal;
			expect(
				refusal.startsWith(
					`${ROOM}'s start of this session drew no answer to read: ${silent.reason}. So the fence its hold began in can't be read back, and no hold is named to end: one that began there after all isn't known to run strict. Spawn it again within ten minutes: it is asked under the same name, which a node that knows start names answers with that start, and its fence is then read back and its hold ended where that isn't strict.`,
				),
				refusal,
			).toBe(true);
			expect(refusal.endsWith(WAY_ON), refusal).toBe(true);
			expect(ends, "no hold was named to end").toEqual([]);
			expect(
				!outcome.ok && outcome.mayStillStart,
				"it may still start, and is said so",
			).toBe(true);
		},
	);

	// A session on a log is never asked again while its name is kept,
	// so its way is to find its hold and end it.
	it("says how to find and end one on a session's log, which is not asked again", async () => {
		const outcome = await spawnHeld(
			{ ...lane({ sandbox: "strict" }), resumes: "ours" },
			async () => ({ ok: false, reason: "answered nothing", mayLand: true }),
			sharing().share,
			named(),
			making().make,
			saying().strict,
		);
		expect(!outcome.ok && outcome.refusal).toContain(
			"isn't known to run strict. Look for it there, as session ours, and end its hold where it runs (mycelium holds HELD end): spawned again from this session within ten minutes it is refused rather than asked again",
		);
	});

	// No node ruled on a start none was there to hear, so the room's
	// node is blamed for nothing and no looser fence is pointed at.
	it("says a start no node heard as nothing started, with no fence to declare instead", async () => {
		const outcome = await spawnHeld(
			lane({ sandbox: "strict" }),
			async () => ({
				ok: false,
				reason: "no mycelium node answered",
				nothingStarted: true,
				unreached: true,
			}),
			sharing().share,
			named(),
			making().make,
			saying().strict,
		);
		expect(!outcome.ok && outcome.refusal).toBe(
			`Nothing was started on ${ROOM}: no mycelium node answered.`,
		);
	});

	// The ask its kept name answers: the same start, named now, whose
	// fence is read back as any is.
	it("is ended by the ask under its kept name, where that start began looser", async () => {
		const names = startNames();
		const { asked, start } = room("fence");
		const { ends, strict } = saying();
		const asking = lane({ sandbox: "strict" });
		await spawnHeld(
			asking,
			async () => ({ ok: false, reason: "answered nothing", mayLand: true }),
			sharing().share,
			names,
			making().make,
			strict,
		);
		const outcome = await spawnHeld(
			asking,
			start,
			sharing().share,
			names,
			making().make,
			strict,
		);
		expect(asked, "it was asked again").toHaveLength(1);
		expect(ends, "the hold that start began was ended").toEqual(["183beccf"]);
		expect(outcome.ok, "it is no start").toBe(false);
	});

	// A node's own refusal of a strict start, as one whose machine
	// declares that it holds no agent says it, is its ruling.
	it("says the room's own refusal machine first, and ends on the ways on", async () => {
		const outcome = await spawnHeld(
			lane({ sandbox: "strict" }),
			async () => ({
				ok: false,
				reason: `${ROOM} can't start this held session strictly fenced: no seat is free`,
				nothingStarted: true,
			}),
			sharing().share,
			named(),
			making().make,
			saying().strict,
		);
		const refusal = outcome.ok ? "" : outcome.refusal;
		expect(
			refusal.startsWith(
				`${ROOM}'s node started nothing strict: ${ROOM} can't start this held session strictly fenced: no seat is free.`,
			),
			refusal,
		).toBe(true);
		expect(refusal.endsWith(WAY_ON), refusal).toBe(true);
	});

	it("is planned as it would start, its room's declaration read", async () => {
		const { after, strict } = saying();
		const outcome = await spawnHeld(
			lane({ sandbox: "strict", dryRun: true }),
			room().start,
			sharing().share,
			named(),
			making().make,
			strict,
		);
		expect(after).toEqual([ROOM]);
		expect(outcome.ok && outcome.message).toContain(
			`Nothing was started. Its hold is ended again unless ${ROOM}'s node says it began in the strict fence.`,
		);
	});

	it("is refused on a plan too, where the room declares it starts none", async () => {
		const outcome = await spawnHeld(
			lane({ sandbox: "strict", dryRun: true }),
			room().start,
			sharing().share,
			named(),
			making().make,
			saying({ kind: "starts none", why: "it declares no launcher" }).strict,
		);
		expect(!outcome.ok && outcome.refusal).toContain(
			`${ROOM} starts no session strict: it declares no launcher.`,
		);
	});

	// Council 000001, A: the machine alone makes it a room's.
	it("is judged so on a room named with no cloud need", async () => {
		const { after, strict } = saying({
			kind: "starts none",
			why: "it declares no launcher",
		});
		const outcome = await spawnHeld(
			lane({ sandbox: "strict", needs: [] }),
			room().start,
			sharing().share,
			named(),
			making().make,
			strict,
		);
		expect(after).toEqual([ROOM]);
		expect(outcome.ok, "it is refused").toBe(false);
	});

	it("asks nothing of a room for a command of the caller's own, which starts as it did", async () => {
		const { asked, start } = room();
		const { after, ends, strict } = saying({ kind: "unknown", why: "" });
		const { made, make } = making();
		const outcome = await spawnHeld(
			lane({ command: "nix flake check", sandbox: "strict" }),
			start,
			sharing().share,
			named(),
			make,
			strict,
		);
		expect(outcome.ok, "it started").toBe(true);
		expect([after, ends], "a command is no session of the room's").toEqual([
			[],
			[],
		]);
		expect(made, "a command is no lane, so no folder is made").toEqual([]);
		expect(
			asked[0]?.folder,
			"it begins where the room's node can enter, not the worker's home",
		).toBe("/wharf/trees");
	});

	it("asks nothing of a machine that is no room", async () => {
		const { after, ends, strict } = saying({ kind: "unknown", why: "" });
		const outcome = await spawnHeld(
			lane({ machine: "kestrel", needs: [], sandbox: "strict" }),
			room("strict").start,
			sharing().share,
			named(),
			making().make,
			strict,
		);
		expect(outcome.ok, "a Mac starts it as before").toBe(true);
		expect([after, ends]).toEqual([[], []]);
		// Its node's word is not its launcher's there, where pi fences
		// itself, so no answer is raised to strict by it.
		expect(outcome.ok && outcome.details.began).toBeUndefined();
	});
});
