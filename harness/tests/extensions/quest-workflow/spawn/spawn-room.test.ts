/**
 * A pi a spawn starts on a cloud room is a lane there, started as
 * start-world starts one (PUR3W9 [237c8138]): at fence, or strict
 * where the room's node declares that it starts a session so and then
 * says the hold began so, in a folder of
 * its own under the room's trees. On 4 December a spawn nobody declared
 * a fence for was refused by the room as it began, with exit 64, after
 * its start had answered as started (WCJQSG [db847c30]), and one that
 * named no folder of the room's began in the worker's home, which the
 * room's node can't enter, so its holder ended with "Permission denied"
 * before pi (PUR3W9 [682afd64]).
 */
import { describe, expect, it, vi } from "vitest";
import {
	heldWords,
	type MakeRoomFolder,
	makeFolderThrough,
	type ShareQuest,
	type StartOnNode,
	spawnHeld,
	startNames,
} from "../../../../extensions/quest-workflow/verbs/spawn-held.ts";
import type { StrictRoom } from "../../../../extensions/quest-workflow/verbs/spawn-room-fence.ts";
import type {
	DeclaredFence,
	FenceDeclaration,
	FenceKind,
} from "../../../../lib/internal/fence/fence-declaration.ts";
import { FIRST_TEXT_VARIABLE } from "../../../../lib/internal/quest/sessions/first-words.ts";
import { roomLaneFor } from "../../../../lib/internal/room/lane.ts";
import { type NodeStart, startedFrom } from "../../../../lib/mesh/node.ts";
import type { Need } from "../../../../lib/mesh/placement.ts";
import type {
	HoldEnded,
	StrictDeclared,
} from "../../../../lib/mesh/strict-start.ts";
import { fakeDriver } from "../../../lib/terminal/fakes.ts";
import { useUnlikeSaid } from "../../../support/unlike-said.ts";

vi.mock("node:os", async (actual) => ({
	...(await actual<typeof import("node:os")>()),
	hostname: () => "osprey",
}));

const ROOM = "skiff-cloud-room-pur3w9-1796385722";

/** The refusals said for a node to count, in each test. */
const unlikeSaid = useUnlikeSaid();
const QUEST = "QEST-20261025-85PKB2";

/** A start's name, a session's kind of id, named at 16:21:29 UTC on 4 December. */
const ONCE = "01a241dc-57a3-7f60-8a1b-2c3d4e5ff6da";

const opening = {
	platform: "linux",
	ancestry: false,
	settings: { drivers: { kitty: { path: "/bin/sh" } } },
	env: { KITTY_PANE: "1" },
} as const;

/** A lane asked of the room from a folder that is no repository's. */
function lane(
	more: {
		sandbox?: DeclaredFence;
		fence?: FenceDeclaration;
		command?: string;
		cwd?: string;
		machine?: string;
		needs?: readonly Need[];
		firstText?: string;
		dryRun?: boolean;
	} = {},
) {
	return {
		machine: more.machine ?? ROOM,
		needs: more.needs ?? [{ kind: "cloud" } as const],
		...(more.sandbox ? { sandbox: more.sandbox } : {}),
		...(more.fence ? { fence: more.fence } : {}),
		command: more.command ?? "pi",
		cwd: more.cwd ?? "/home/joel/.local/share/pi/quests/QEST-20261025-85PKB2",
		home: "/home/joel",
		questId: QUEST,
		layout: "tab",
		...(more.firstText !== undefined ? { firstText: more.firstText } : {}),
		options: {
			...opening,
			drivers: [fakeDriver("kitty")],
			dryRun: more.dryRun ?? false,
		},
	} as const;
}

/**
 * A room's node that starts whatever it is asked, keeping each ask, and
 * says the hold began in `began`, or says no fence where that is none.
 */
function room(began?: FenceKind) {
	const asked: NodeStart[] = [];
	const start: StartOnNode = async (one) => {
		asked.push(one);
		return {
			ok: true,
			started: {
				machine: one.machine,
				held: "183beccf",
				folder: one.folder ?? "/home/worker",
				attach: ["mycelium", "attach", "183beccf"],
				...(began ? { fence: began } : {}),
			},
		};
	};
	return { asked, start };
}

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

/**
 * Sharing that answers `answer`, keeping each quest it shared and whether
 * it was given as a seat's own.
 */
function sharing(answer: Awaited<ReturnType<ShareQuest>> = { ok: true }) {
	const shared: string[] = [];
	const seated: (boolean | undefined)[] = [];
	const share: ShareQuest = async (questId, _machine, seat) => {
		shared.push(questId);
		seated.push(seat);
		return answer;
	};
	return { shared, seated, share };
}

/** Folder-making that answers `answer`, keeping what it was asked to make. */
function making(answer: Awaited<ReturnType<MakeRoomFolder>> = { ok: true }) {
	const made: [string, string][] = [];
	const make: MakeRoomFolder = async (machine, folder) => {
		made.push([machine, folder]);
		return answer;
	};
	return { made, make };
}

/** Names that give every start `ONCE`, as a first ask is named. */
const named = () => ({
	...startNames(),
	nameFor: () => ONCE,
});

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
			expect(!outcome.ok && outcome.mayStillStart).toBe(true);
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

describe("the level a pi starts at on a cloud room", () => {
	// A room's node raises a start handed no fence to its fence.
	it("starts at the room's fence level when it is handed no fence, and says so", async () => {
		const { asked, start } = room();
		const { made, make } = making();
		const outcome = await spawnHeld(
			lane(),
			start,
			sharing().share,
			named(),
			make,
		);
		expect(asked[0]?.command).toEqual([
			"env",
			`QUEST_WORKFLOW_AUTOLOAD_ID=${QUEST}`,
			"pi",
		]);
		expect(made, "it is a lane, with a folder of its own").toEqual([
			[ROOM, roomLaneFor(QUEST, ONCE)],
		]);
		expect(outcome.ok && outcome.message).toContain(
			"A cloud room starts every session at its own fence level, this one too, though nobody declared it.",
		);
	});

	// Three spawns naming their room on 4 December were told nothing of
	// the level they started at: the sentence waited on a cloud need.
	it("says the room's fence level of a room named as the machine, with no cloud need", async () => {
		const outcome = await spawnHeld(
			lane({ needs: [] }),
			room().start,
			sharing().share,
			named(),
			making().make,
		);
		expect(outcome.ok && outcome.message).toContain(
			"A cloud room starts every session at its own fence level, this one too, though nobody declared it.",
		);
	});

	it("says nothing of the room's level to a spawn that declared fence", async () => {
		const outcome = await spawnHeld(
			lane({ needs: [], sandbox: "fence" }),
			room().start,
			sharing().share,
			named(),
			making().make,
		);
		expect(outcome.ok && outcome.message).not.toContain("its own fence level");
	});

	// Council 000002 on #2809, F1: a reopen is handed no fence whatever
	// was declared, since it keeps its own.
	it("starts a session reopened by its command, which is handed no fence", async () => {
		const { asked, start } = room();
		const outcome = await spawnHeld(
			lane({ command: "pi --session 0a1b2c3d" }),
			start,
			sharing().share,
			named(),
			making().make,
		);
		expect(outcome.ok && outcome.message).toContain("Started a held session");
		expect(asked).toHaveLength(1);
		expect(asked[0]?.command.slice(-3)).toEqual([
			"pi",
			"--session",
			"0a1b2c3d",
		]);
	});

	it("starts once the spawn hands it the fence, and says the fence its node says it began in", async () => {
		const { asked, start } = room("fence");
		const outcome = await spawnHeld(
			lane({ sandbox: "fence" }),
			start,
			sharing().share,
			named(),
			making().make,
		);
		expect(outcome.ok, "it started").toBe(true);
		expect(outcome.ok && outcome.details.began).toBe("fence");
		expect(asked[0]?.command).toEqual([
			"env",
			`QUEST_WORKFLOW_AUTOLOAD_ID=${QUEST}`,
			"PI_SANDBOX=fence",
			"PI_FENCE_DECLARED=1",
			"pi",
		]);
	});
});

// A room's launcher starts a session only for a command whose first
// word, after at most `env` and its variables, is `pi`: one sent
// through `sh -c` it runs as the worker inside the fence, where the
// room's pi can't start. Three such starts on 4 December were each held,
// answered as started, and never became a pi (85PKB2 [955c7747]).
describe("the words a pi is started by on a cloud room", () => {
	it("are pi's own, word for word, after the variables, through no shell", async () => {
		const { asked, start } = room();
		await spawnHeld(
			lane({
				sandbox: "fence",
				command: "pi --model anthropic/claude-fable-5-2:high",
				firstText: "Say hello.\nThen wait; ask nothing.",
			}),
			start,
			sharing().share,
			named(),
			making().make,
		);
		expect(asked[0]?.command).toEqual([
			"env",
			`QUEST_WORKFLOW_AUTOLOAD_ID=${QUEST}`,
			`${FIRST_TEXT_VARIABLE}=Say hello.\nThen wait; ask nothing.`,
			"PI_SANDBOX=fence",
			"PI_FENCE_DECLARED=1",
			"pi",
			"--model",
			"anthropic/claude-fable-5-2:high",
		]);
	});

	it("are refused here where the room's launcher couldn't take them for pi", async () => {
		for (const command of [
			'pi "say hello"',
			"pi --name a&b",
			"pi $(id)",
			"/nix/store/abc-pi/bin/pi",
			"mycelium --realm work hold -- pi",
		]) {
			const { asked, start } = room();
			const { shared, share } = sharing();
			const { made, make } = making();
			const outcome = await spawnHeld(
				lane({ sandbox: "fence", command }),
				start,
				share,
				named(),
				make,
			);
			expect(!outcome.ok && outcome.refusal, command).toContain(
				`Nothing was started: ${ROOM} is a cloud room, which starts a session only for pi named bare with plain words, told word for word.`,
			);
			expect(!outcome.ok && outcome.refusal, command).toContain(
				`This command isn't that: ${command}.`,
			);
			expect([asked, shared, made], command).toEqual([[], [], []]);
		}
	});

	it("go through a shell as before on a machine that is no room", async () => {
		const { asked, start } = room();
		await spawnHeld(
			lane({ machine: "kestrel", needs: [], sandbox: "fence" }),
			start,
			sharing().share,
			named(),
			making().make,
		);
		expect(asked[0]?.command).toEqual(
			heldWords("pi", QUEST, undefined, undefined, "fence"),
		);
		expect(asked[0]?.command.slice(-3)).toEqual(["sh", "-c", "pi"]);
	});

	it("go through a shell for a command of the caller's own", async () => {
		const { asked, start } = room();
		await spawnHeld(
			lane({ command: "nix flake check" }),
			start,
			sharing().share,
			named(),
			making().make,
		);
		expect(asked[0]?.command.slice(-3)).toEqual([
			"sh",
			"-c",
			"nix flake check",
		]);
	});
});

describe("the folder a lane begins in on a cloud room", () => {
	it("is named for its quest, its start's time and its start's name", () => {
		expect(roomLaneFor(QUEST, ONCE)).toBe(
			"/wharf/trees/85pkb2-1204162129-4e5ff6da",
		);
	});

	it("holds only lowercase letters, digits and hyphens, whatever names it", () => {
		expect(roomLaneFor("QEST 1/../x", "not; a name $(rm)")).toMatch(
			/^\/wharf\/trees\/[a-z0-9-]+$/,
		);
		expect(roomLaneFor("", "")).toBe("/wharf/trees/lane");
	});

	it("is made on the room first, then named to its node", async () => {
		const { asked, start } = room();
		const { made, make } = making();
		const outcome = await spawnHeld(
			lane({ sandbox: "fence" }),
			start,
			sharing().share,
			named(),
			make,
		);
		const folder = roomLaneFor(QUEST, ONCE);
		expect(made).toEqual([[ROOM, folder]]);
		expect(asked[0]?.folder).toBe(folder);
		expect(outcome.ok && outcome.message).toContain(`begun in ${folder}`);
	});

	// 85PKB2 [955c7747]: a start naming a checkout under /wharf/src, which
	// the room didn't hold, began in the worker's home; and the room bar
	// begins a session only under its trees, whatever checkout it holds.
	it("is a lane's own for work in a repository too, whose checkout the room may not hold", async () => {
		const { asked, start } = room();
		const { made, make } = making();
		await spawnHeld(
			lane({ sandbox: "fence", cwd: "/home/joel/src/work.pi" }),
			start,
			sharing().share,
			named(),
			make,
		);
		const folder = roomLaneFor(QUEST, ONCE);
		expect(made).toEqual([[ROOM, folder]]);
		expect(asked[0]?.folder).toBe(folder);
	});

	it("is a lane's own where the spawn named the room's trees themselves, or a folder beside them", async () => {
		const folder = roomLaneFor(QUEST, ONCE);
		for (const cwd of ["/wharf/trees", "/wharf/trees/", "/wharf/src/wharf"]) {
			const { asked, start } = room();
			const { made, make } = making();
			await spawnHeld(
				lane({ sandbox: "fence", cwd }),
				start,
				sharing().share,
				named(),
				make,
			);
			expect(made, cwd).toEqual([[ROOM, folder]]);
			expect(asked[0]?.folder, cwd).toBe(folder);
		}
	});

	it("is the room's own checkout, made by nobody, for a command of the caller's in a repository", async () => {
		const { asked, start } = room();
		const { made, make } = making();
		await spawnHeld(
			lane({ command: "nix flake check", cwd: "/home/joel/src/core.nix" }),
			start,
			sharing().share,
			named(),
			make,
		);
		expect(made).toEqual([]);
		expect(asked[0]?.folder).toBe("/wharf/src/core.nix");
	});

	it("is a room's folder the spawn named, as it named it", async () => {
		const { asked, start } = room();
		const { made, make } = making();
		await spawnHeld(
			{
				...lane({ sandbox: "fence", cwd: "/wharf/trees/mine" }),
				cwdSource: "given",
			},
			start,
			sharing().share,
			named(),
			make,
		);
		expect(made).toEqual([]);
		expect(asked[0]?.folder).toBe("/wharf/trees/mine");
	});

	// A start the node never answered may still land, so it is asked
	// again under its kept name, and must name the folder it made.
	it("is the same folder when its start is asked again under its kept name", async () => {
		const names = startNames();
		const folders: (string | undefined)[] = [];
		const silent: StartOnNode = async (one) => {
			folders.push(one.folder);
			return { ok: false, reason: "answered nothing", mayLand: true };
		};
		const asking = lane({ sandbox: "fence" });
		const { made, make } = making();
		await spawnHeld(asking, silent, sharing().share, names, make);
		await spawnHeld(asking, silent, sharing().share, names, make);
		expect(folders[0]).toMatch(/^\/wharf\/trees\/85pkb2-\d{10}-[0-9a-f]{8}$/);
		expect(folders[1], "the folder the first ask made").toBe(folders[0]);
		expect(made.map(([, folder]) => folder)).toEqual(folders);
	});

	// A desktop's node answered two starts on a room so on 4 December; each
	// had landed, was read as nothing started and asked afresh, and four
	// pis ran where two were meant.
	it("is asked under the same name after its link dropped before the room answered", async () => {
		const names = startNames();
		const asked: NodeStart[] = [];
		const dropped: StartOnNode = async (one) => {
			asked.push(one);
			return startedFrom(
				JSON.stringify({
					Err: `the link to ${ROOM} dropped before it answered`,
				}),
			);
		};
		const asking = lane({ sandbox: "fence" });
		const first = await spawnHeld(
			asking,
			dropped,
			sharing().share,
			names,
			making().make,
		);
		expect(first).toMatchObject({ ok: false, mayStillStart: true });
		expect(!first.ok && first.refusal).toContain(
			`No answer came from ${ROOM}'s start: the link to ${ROOM} dropped before it answered. It may still start there`,
		);
		expect(!first.ok && first.refusal).not.toContain("Nothing was started");
		await spawnHeld(asking, dropped, sharing().share, names, making().make);
		expect(asked[1]?.once, "the name the first ask went under").toBe(
			asked[0]?.once,
		);
		expect(asked[1]?.folder, "and its folder").toBe(asked[0]?.folder);
	});

	it("is another folder for another start of the same quest", async () => {
		const names = startNames();
		const { asked, start } = room();
		const asking = lane({ sandbox: "fence" });
		await spawnHeld(asking, start, sharing().share, names, making().make);
		await spawnHeld(asking, start, sharing().share, names, making().make);
		expect(asked[1]?.folder).not.toBe(asked[0]?.folder);
	});

	it("is the room's trees when it can't be made, and the lane is told to make its own", async () => {
		const { asked, start } = room();
		const { make } = making({ ok: false, reason: "no link reaches it" });
		const outcome = await spawnHeld(
			lane({ sandbox: "fence", firstText: "Carry on with your quest." }),
			start,
			sharing().share,
			named(),
			make,
		);
		const folder = roomLaneFor(QUEST, ONCE);
		expect(asked[0]?.folder, "never the worker's home").toBe("/wharf/trees");
		expect(outcome.ok && outcome.message).toContain(
			`Its folder ${folder} couldn't be made there (no link reaches it), so it begins in /wharf/trees and is told to make its own.`,
		);
		const told = asked[0]?.command.find((word) =>
			word.startsWith(`${FIRST_TEXT_VARIABLE}=`),
		);
		expect(told).toContain("Carry on with your quest.");
		expect(told).toContain(`mkdir ${folder}`);
	});

	it("is made by no plan, which says it would be", async () => {
		const { asked, start } = room();
		const { made, make } = making();
		const outcome = await spawnHeld(
			lane({ sandbox: "fence", dryRun: true }),
			start,
			sharing().share,
			named(),
			make,
		);
		expect(made).toEqual([]);
		expect(asked).toEqual([]);
		expect(outcome.ok && outcome.message).toContain(
			"to start a held session in a folder of its own made under /wharf/trees",
		);
	});
});

describe("the quest a room's lane is given", () => {
	it("is given as a seat's own, to write as well as read, so its record comes home", async () => {
		const { start } = room();
		const { shared, seated, share } = sharing();
		await spawnHeld(
			lane({ sandbox: "fence" }),
			start,
			share,
			named(),
			making().make,
		);
		expect(shared).toEqual([QUEST]);
		expect(seated).toEqual([true]);
	});

	it("is given to read alone on a machine that is no room", async () => {
		const { start } = room();
		const { seated, share } = sharing();
		await spawnHeld(
			lane({ machine: "kestrel", needs: [] }),
			start,
			share,
			named(),
			making().make,
		);
		expect(seated).toEqual([false]);
	});

	it("says so when a mycelium that knows neither word for a session's own share gave it to read alone", async () => {
		const { start } = room();
		const outcome = await spawnHeld(
			lane({ sandbox: "fence" }),
			start,
			sharing({ ok: true, readOnly: true }).share,
			named(),
			making().make,
		);
		expect(outcome.ok && outcome.message).toContain(
			`Its hypha was shared there to read only, since this machine's mycelium has neither share --for-a-session nor its older --seat, so what the session writes of its record stays on ${ROOM}.`,
		);
	});

	// The answer goes to whoever spawned it. The session reads none of
	// it, and its ticks and journal lines would stay on the room unsaid.
	it("tells the session too, after its first words, where it was given to read alone", async () => {
		const { asked, start } = room();
		await spawnHeld(
			lane({ sandbox: "fence", firstText: "Say hello." }),
			start,
			sharing({ ok: true, readOnly: true }).share,
			named(),
			making().make,
		);
		expect(asked[0]?.command).toContain(
			`${FIRST_TEXT_VARIABLE}=Say hello.\n\nYour hypha is shared with this room to read only, since the machine that started you has a mycelium that knows neither share --for-a-session nor its older --seat. What you write of its record here, a tick or a journal line, stays on this room and reaches no other machine.`,
		);
	});

	it("tells a session nothing of it that was given as a seat's own, or given no first words", async () => {
		const seat = room();
		await spawnHeld(
			lane({ sandbox: "fence", firstText: "Say hello." }),
			seat.start,
			sharing().share,
			named(),
			making().make,
		);
		const wordless = room();
		await spawnHeld(
			lane({ sandbox: "fence" }),
			wordless.start,
			sharing({ ok: true, readOnly: true }).share,
			named(),
			making().make,
		);

		expect(seat.asked[0]?.command).toContain(
			`${FIRST_TEXT_VARIABLE}=Say hello.`,
		);
		expect(
			wordless.asked[0]?.command.filter((word) =>
				word.startsWith(`${FIRST_TEXT_VARIABLE}=`),
			),
		).toEqual([]);
	});

	it("names the bare share to run where a mycelium with no word for a session's own couldn't share it at all", async () => {
		const { start } = room();
		const unshared = await spawnHeld(
			lane({ sandbox: "fence" }),
			start,
			sharing({ ok: false, reason: "no link reaches it", readOnly: true })
				.share,
			named(),
			making().make,
		);
		expect(unshared.ok && unshared.message).toContain(
			`run mycelium share ${QUEST} --to ${ROOM} --wait to give it one.`,
		);
	});

	it("is named with --for-a-session by a plan, which names the older word beside it, and by what a failed share says to run, which names the older word where that was the one asked", async () => {
		const { start } = room();
		const planned = await spawnHeld(
			lane({ sandbox: "fence", dryRun: true }),
			start,
			sharing().share,
			named(),
			making().make,
		);
		expect(planned.ok && planned.message).toContain(
			`run mycelium share ${QUEST} --to ${ROOM} --for-a-session (--seat where its mycelium knows only that), then `,
		);
		const unshared = await spawnHeld(
			lane({ sandbox: "fence" }),
			start,
			sharing({ ok: false, reason: "no link reaches it" }).share,
			named(),
			making().make,
		);
		expect(unshared.ok && unshared.message).toContain(
			`run mycelium share ${QUEST} --to ${ROOM} --wait --for-a-session to give it one.`,
		);
		const older = await spawnHeld(
			lane({ sandbox: "fence" }),
			start,
			sharing({ ok: false, reason: "no link reaches it", word: "--seat" })
				.share,
			named(),
			making().make,
		);
		expect(older.ok && older.message).toContain(
			`run mycelium share ${QUEST} --to ${ROOM} --wait --seat to give it one.`,
		);
	});
});

describe("making a lane's folder through mycelium", () => {
	const folder = "/wharf/trees/85pkb2-1204162129-4e5ff6da";

	it("runs mkdir on the room, begun in its trees, and takes its word that the folder is ready", async () => {
		const ran: (readonly string[])[] = [];
		const make = makeFolderThrough(async (program, args) => {
			ran.push([program, ...args]);
			return { code: 0, stdout: `folder-ready ${folder}\n`, stderr: "" };
		});
		expect(await make(ROOM, folder)).toEqual({ ok: true });
		expect(ran[0]?.slice(0, 8)).toEqual([
			"mycelium",
			"run",
			"--need",
			`machine=${ROOM}`,
			"--folder",
			"/wharf/trees",
			"--",
			"/run/current-system/sw/bin/bash",
		]);
		expect(ran[0]?.at(-1), "the folder is the script's $0").toBe(folder);
	});

	it("counts a run that doesn't say the folder is ready as not made", async () => {
		const quiet = makeFolderThrough(async () => ({
			code: 0,
			stdout: "",
			stderr: "",
		}));
		expect(await quiet(ROOM, folder)).toEqual({
			ok: false,
			reason: "mycelium run exited 0 and said nothing that shows",
		});
		const other = makeFolderThrough(async () => ({
			code: 0,
			stdout: "folder-ready /wharf/trees/another\n",
			stderr: "",
		}));
		expect((await other(ROOM, folder)).ok, "another folder's word").toBe(false);
	});

	// PUR3W9 [0828d25e]: a tainted room's refusal came as one 8,444-byte
	// line naming every machine of the realm.
	it("says what mycelium said of the room itself, of a line naming every machine", async () => {
		const others = Array.from(
			{ length: 40 },
			(_, at) => `skiff-cloud-room-other-${at} isn't ${ROOM}`,
		).join("; ");
		const make = makeFolderThrough(async () => ({
			code: 255,
			stdout: "",
			stderr: `mycelium: nowhere: osprey isn't ${ROOM}; ${others}; ${ROOM} refuses: not yet keyed and at main; kestrel isn't ${ROOM}\n`,
		}));
		expect(await make(ROOM, folder)).toEqual({
			ok: false,
			reason: `${ROOM} refuses: not yet keyed and at main`,
		});
	});

	it("says why a run that failed did", async () => {
		const make = makeFolderThrough(async () => ({
			code: 1,
			stdout: "",
			stderr: "mycelium: no machine answers the need\n",
		}));
		expect(await make(ROOM, folder)).toEqual({
			ok: false,
			reason: "mycelium: no machine answers the need",
		});
	});
});
