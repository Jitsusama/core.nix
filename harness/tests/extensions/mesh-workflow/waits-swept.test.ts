/**
 * The sweep of every quest's file of what waits on the person: what an
 * ended quest left, what the daemon found done, sessions gone, and what
 * waits later while no session runs on its quest.
 */
import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	SWEEP_EVERY_MS,
	sweepWaits,
	UNHEARD_OWNER_MS,
	type WaitsSweep,
} from "../../../extensions/mesh-workflow/peer/waits-swept.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { toDosToSay } from "../../../lib/mesh/presence-to-dos.ts";
import {
	addWaiting,
	type WaitingItem,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";
import { presence } from "../../lib/mesh/presence/support/presences.ts";

let folder: string;
beforeEach(() => {
	folder = join(mkdtempSync(join(tmpdir(), "waits-swept-")), "waiting");
});
afterEach(() => rmSync(join(folder, ".."), { recursive: true, force: true }));

const LIVE = "QEST-20261120-M6HZ8T";
const IDLE = "QEST-20261125-5WZ3HG";
const DONE = "QEST-20261102-EY17AD";
const NOW = Date.parse("2026-12-03T08:30:00.000Z");
const LONG_AGO = new Date(NOW - UNHEARD_OWNER_MS - 60_000).toISOString();

const item = (over: Partial<WaitingItem> = {}): WaitingItem => ({
	id: "approve",
	title: "Approve the proofs",
	why: "Only Joel can",
	minutes: 2,
	window: null,
	quest: LIVE,
	ready: true,
	doneWhen: { by: "person" },
	raisedAt: LONG_AGO,
	...over,
});

/** A sweep over `heard`, of which `gone` the census finds gone. */
const sweep = (
	heard: readonly Presence[],
	gone: readonly string[] = [],
	over: Partial<WaitsSweep> = {},
): WaitsSweep => ({
	folder,
	session: "ME",
	presences: { listed: async () => [...heard] },
	judge: async (listed) => ({
		present: listed.filter((one) => !gone.includes(one.session)),
		gone: listed.filter((one) => gone.includes(one.session)),
		resuming: [],
	}),
	ended: (quest) => quest === DONE,
	locked: (_quest, change) => change(),
	carried: () => true,
	...over,
});

describe("a sweep of what waits on the person", () => {
	it("takes away an ended quest's items and what the daemon found done", async () => {
		addWaiting(folder, item({ quest: DONE }));
		addWaiting(folder, item({ quest: IDLE, id: "checked" }));
		mkdirSync(join(folder, "..", "verdicts"));
		writeFileSync(
			join(folder, "..", "verdicts", "verdicts.json"),
			JSON.stringify({
				v: 1,
				items: { [`${IDLE}:checked`]: { state: "done", at: "t" } },
			}),
		);

		expect(
			await sweepWaits(sweep([presence({ session: "ME", quest: LIVE })]), NOW),
		).toBe(2);
		expect(waitingOf(folder, DONE)).toEqual([]);
		expect(waitingOf(folder, IDLE)).toEqual([]);
	});

	it("says an item's session ended once the census finds it gone, or the mesh never heard it", async () => {
		const owner = (session: string) => ({ session, address: session });
		addWaiting(folder, item({ id: "gone", owner: owner("S1") }));
		addWaiting(folder, item({ id: "unheard", owner: owner("S2") }));
		addWaiting(
			folder,
			item({
				id: "just raised",
				owner: owner("S3"),
				raisedAt: new Date(NOW - 60_000).toISOString(),
			}),
		);
		addWaiting(folder, item({ id: "running", owner: owner("ME") }));
		const heard = [
			presence({ session: "S1", quest: LIVE }),
			presence({ session: "ME", quest: LIVE }),
		];

		await sweepWaits(sweep(heard, ["S1"]), NOW);

		expect(
			Object.fromEntries(
				waitingOf(folder, LIVE).map((one) => [one.id, one.owner?.state]),
			),
		).toEqual({
			gone: "ended",
			unheard: "ended",
			"just raised": undefined,
			running: undefined,
		});
	});

	it("puts off what only the person settles while no session runs on its quest, and readies it again once one does", async () => {
		addWaiting(folder, item({ quest: IDLE }));
		const elsewhere = [presence({ session: "ME", quest: LIVE })];

		await sweepWaits(sweep(elsewhere), NOW);
		expect(waitingOf(folder, IDLE)[0]).toMatchObject({
			ready: false,
			wasReady: true,
		});

		const back = [...elsewhere, presence({ session: "S7", quest: IDLE })];
		await sweepWaits(sweep(back), NOW + SWEEP_EVERY_MS);
		expect(waitingOf(folder, IDLE)[0]).toMatchObject({ ready: true });
		expect(waitingOf(folder, IDLE)[0]).not.toHaveProperty("wasReady");
	});

	it("takes away an item its session says from another machine alone, since it was last said here", async () => {
		const owned = (session: string) => ({ session, address: session });
		const since = new Date(NOW - 1000).toISOString();
		const there = (session: string, ...ids: string[]) =>
			presence({
				session,
				quest: LIVE,
				machine: "kestrel",
				at: since,
				toDos: toDosToSay(ids.map((id) => item({ id }))),
			});
		addWaiting(folder, item({ id: "moved", owner: owned("S1") }));
		// One an arrival kept nothing of, as an older harness's does.
		addWaiting(folder, item({ id: "unsaid there", owner: owned("S1") }));
		addWaiting(folder, item({ id: "here too", owner: owned("S2") }));
		addWaiting(
			folder,
			item({
				id: "said here since",
				owner: owned("S3"),
				checkedAt: new Date(NOW).toISOString(),
			}),
		);
		const heard = [
			presence({ session: "ME", quest: LIVE }),
			there("S1", "moved"),
			presence({ session: "S2", quest: LIVE }),
			there("S2", "here too"),
			there("S3", "said here since"),
		];

		await sweepWaits(sweep(heard), NOW);

		expect(waitingOf(folder, LIVE).map((one) => one.id)).toEqual([
			"unsaid there",
			"here too",
			"said here since",
		]);
	});

	it("keeps an item said from another machine under the id of a session no carry took from here", async () => {
		const since = new Date(NOW - 1000).toISOString();
		const owner = (session: string) => ({ session, address: session });
		addWaiting(folder, item({ id: "carried", owner: owner("S1") }));
		addWaiting(folder, item({ id: "never carried", owner: owner("S2") }));
		const saying = (session: string, id: string) =>
			presence({
				session,
				quest: LIVE,
				machine: "kestrel",
				at: since,
				toDos: toDosToSay([item({ id })]),
			});
		const heard = [
			presence({ session: "ME", quest: LIVE }),
			saying("S1", "carried"),
			saying("S2", "never carried"),
		];
		const asked: string[] = [];
		const carried = (session: string): boolean => {
			asked.push(session);
			return session === "S1";
		};

		await sweepWaits(sweep(heard, [], { carried }), NOW);

		expect(waitingOf(folder, LIVE).map((one) => one.id)).toEqual([
			"never carried",
		]);
		// Asked only of a session whose item would go, once a sweep.
		expect(asked.sort()).toEqual(["S1", "S2"]);
	});

	it("takes away an item another session says where its carried session landed, as one that took it up there", async () => {
		const owner = (session: string) => ({ session, address: session });
		addWaiting(folder, item({ id: "taken up", owner: owner("S1") }));
		addWaiting(folder, item({ id: "of another quest", owner: owner("S1") }));
		const heard = [
			presence({ session: "ME", quest: LIVE }),
			// The session that took its place there, as a rollover does.
			presence({
				session: "S1-NEXT",
				quest: LIVE,
				machine: "kestrel",
				at: new Date(NOW - 1000).toISOString(),
				toDos: toDosToSay([
					item({ id: "taken up" }),
					item({ id: "of another quest", quest: IDLE }),
				]),
			}),
		];

		await sweepWaits(sweep(heard), NOW);

		expect(waitingOf(folder, LIVE).map((one) => one.id)).toEqual([
			"of another quest",
		]);
	});

	// An item that says again another's, or came with its session's
	// carry, bears a time from before its session was heard here.
	it("gives a session the mesh hasn't heard its ten minutes from the item's last saying, not its first raising", async () => {
		const owner = { session: "S1", address: "S1" };
		const said = new Date(NOW - 60_000).toISOString();
		addWaiting(folder, item({ id: "said again", owner, checkedAt: said }));
		addWaiting(folder, item({ id: "long said", owner, checkedAt: LONG_AGO }));

		await sweepWaits(sweep([presence({ session: "ME", quest: LIVE })]), NOW);

		expect(
			waitingOf(folder, LIVE).map((one) => [one.id, one.owner?.state]),
		).toEqual([
			["said again", undefined],
			["long said", "ended"],
		]);
	});

	// One room hears another's sessions only as stubs a home node
	// passes on, which say who a session is and nothing of its to-dos:
	// there an item is never heard said, and its copy stood for good.
	// This machine can't see that the item stands where it went, so the
	// copy is moved aside, whole, and never deleted.
	const CARRIED = NOW - 3_600_000;
	const since = new Date(CARRIED + 60_000).toISOString();

	it("sets aside an item the done file of its session's carry from here names, once that session is heard living on another machine", async () => {
		const ended = (session: string) => ({
			session,
			address: session,
			state: "ended" as const,
		});
		addWaiting(folder, item({ id: "went", said: 5, owner: ended("S1") }));
		// Said here since its carry named it: another saying than went.
		addWaiting(folder, item({ id: "said since", said: 9, owner: ended("S1") }));
		addWaiting(folder, item({ id: "unnamed", said: 5, owner: ended("S1") }));
		// Its carry may yet fail: nothing says its session runs elsewhere.
		addWaiting(folder, item({ id: "in flight", said: 5, owner: ended("S2") }));
		// Heard from another machine only as it was before its carry: its
		// earlier stay there, which a node that can't be asked leaves listed.
		addWaiting(folder, item({ id: "stale", said: 5, owner: ended("S3") }));
		// Opened here again while a copy of it runs elsewhere.
		addWaiting(folder, item({ id: "here too", said: 5, owner: ended("S4") }));
		// The carry named `went` of this hypha, not of that one.
		addWaiting(
			folder,
			item({ id: "went", quest: IDLE, said: 5, owner: ended("S1") }),
		);
		const [stood] = waitingOf(folder, LIVE);
		const heard = [
			presence({ session: "ME", quest: LIVE }),
			// A stub: who it is and where it lives, and no to-do of it.
			presence({
				session: "S1",
				machine: "kestrel",
				relayedFrom: "osprey",
				at: since,
			}),
			presence({
				session: "S3",
				machine: "kestrel",
				at: new Date(CARRIED - 60_000).toISOString(),
			}),
			presence({ session: "S4", machine: "kestrel", at: since }),
			presence({ session: "S4", quest: LIVE }),
		];
		const over = {
			carried: () => true,
			named: () => ({
				at: CARRIED,
				toDos: toDosToSay(
					["went", "said since", "in flight", "stale", "here too"].map((id) =>
						item({ id, said: 5 }),
					),
				),
			}),
		};

		await sweepWaits(sweep(heard, [], over), NOW);

		expect(waitingOf(folder, LIVE).map((one) => one.id)).toEqual([
			"said since",
			"unnamed",
			"in flight",
			"stale",
			"here too",
		]);
		expect(
			waitingOf(folder, IDLE).map((one) => one.id),
			"another hypha's item of the same name",
		).toEqual(["went"]);
		const aside = join(folder, "..", "waiting-set-aside");
		expect(readdirSync(aside), "by its hypha's tag and the second").toEqual([
			"M6HZ8T-20261203T083000Z.json",
		]);
		const kept = JSON.parse(
			readFileSync(join(aside, "M6HZ8T-20261203T083000Z.json"), "utf8"),
		);
		expect(kept.quest).toBe(LIVE);
		expect(kept.items, "each as it stood").toEqual([stood]);
		expect(kept.why).toEqual([
			`${LIVE}:went, of session S1 (S1): its session was carried from here at 2026-12-03T07:30:00.000Z, and is heard living on osprey.`,
		]);
	});

	/** A sweep in which S1, whose carry from here named `went`, is heard living elsewhere. */
	const wentSweep = () => {
		const owner = { session: "S1", address: "S1", state: "ended" as const };
		addWaiting(folder, item({ id: "went", said: 5, owner }));
		return sweep(
			[
				presence({ session: "ME", quest: LIVE }),
				presence({ session: "S1", machine: "kestrel", at: since }),
			],
			[],
			{
				named: () => ({
					at: CARRIED,
					toDos: toDosToSay([item({ id: "went", said: 5 })]),
				}),
			},
		);
	};
	const aside = () => join(folder, "..", "waiting-set-aside");

	it("keeps what it sets aside in the folder it is given", async () => {
		const into = join(folder, "..", "state", "set-aside");

		await sweepWaits({ ...wentSweep(), asideInto: into }, NOW);

		expect(readdirSync(into)).toEqual(["M6HZ8T-20261203T083000Z.json"]);
		expect(waitingOf(folder, LIVE)).toEqual([]);
	});

	// A link in the folder's place would have the sweep write wherever
	// it leads, a hypha's own file of what waits among it.
	it("sets nothing aside into a link laid in its folder's place", async () => {
		const elsewhere = join(folder, "..", "elsewhere");
		mkdirSync(elsewhere);
		symlinkSync(elsewhere, aside());

		await sweepWaits(wentSweep(), NOW);

		expect(readdirSync(elsewhere)).toEqual([]);
		expect(waitingOf(folder, LIVE).map((one) => one.id)).toEqual(["went"]);
	});

	it("never writes over a file set aside before it", async () => {
		mkdirSync(aside());
		const before = join(aside(), "M6HZ8T-20261203T083000Z.json");
		writeFileSync(before, "set aside before");

		await sweepWaits(wentSweep(), NOW);

		expect(readFileSync(before, "utf8")).toBe("set aside before");
		expect(readdirSync(aside()).sort()).toEqual([
			"M6HZ8T-20261203T083000Z-2.json",
			"M6HZ8T-20261203T083000Z.json",
		]);
		expect(waitingOf(folder, LIVE)).toEqual([]);
	});

	// Nothing of the person's ends before what holds it stands.
	it("leaves the copy where it stands when it can't be set aside, names why in its mark, and sweeps the rest of its file", async () => {
		writeFileSync(aside(), "no folder");
		const swept = wentSweep();
		addWaiting(folder, item({ id: "checked" }));
		mkdirSync(join(folder, "..", "verdicts"));
		writeFileSync(
			join(folder, "..", "verdicts", "verdicts.json"),
			JSON.stringify({
				v: 1,
				items: { [`${LIVE}:checked`]: { state: "done", at: "t" } },
			}),
		);

		await sweepWaits(swept, NOW);

		expect(waitingOf(folder, LIVE).map((one) => one.id)).toEqual(["went"]);
		const mark = JSON.parse(readFileSync(join(folder, ".swept"), "utf8"));
		expect(mark.unswept).toHaveLength(1);
		expect(mark.unswept[0].quest).toBe(LIVE);
		expect(mark.unswept[0].why).toMatch(
			/^1 item couldn't be set aside and stays: .*EEXIST/,
		);
	});

	it("sweeps once in a while across the machine, whichever session asks", async () => {
		addWaiting(folder, item({ quest: DONE }));
		const heard = [presence({ session: "ME", quest: LIVE })];
		await sweepWaits(sweep(heard), NOW);
		addWaiting(folder, item({ quest: DONE }));

		expect(
			await sweepWaits(sweep(heard, [], { session: "OTHER" }), NOW + 60_000),
			"another session's turn waits",
		).toBe(0);
		expect(waitingOf(folder, DONE)).toHaveLength(1);
		expect(
			await sweepWaits(
				sweep(heard, [], { session: "OTHER" }),
				NOW + SWEEP_EVERY_MS,
			),
		).toBe(1);
		expect(
			JSON.parse(readFileSync(join(folder, ".swept"), "utf8")),
		).toMatchObject({ session: "OTHER" });
	});

	it("judges no session gone when the mesh lists none, as a read that found nothing", async () => {
		addWaiting(folder, item({ owner: { session: "S1", address: "S1" } }));

		expect(await sweepWaits(sweep([]), NOW)).toBe(0);
		expect(waitingOf(folder, LIVE)[0]).toEqual(
			item({ owner: { session: "S1", address: "S1" } }),
		);
	});

	// Council 000016, D: one quest's lock failing stopped every quest after it.
	it("sweeps the other quests when one quest's lock fails", async () => {
		addWaiting(folder, item({ quest: IDLE }));
		addWaiting(folder, item({ quest: "QEST-20261126-OTHER1" }));
		const elsewhere = [presence({ session: "ME", quest: LIVE })];

		const changed = await sweepWaits(
			sweep(elsewhere, [], {
				locked: (quest, change) => {
					if (quest === IDLE) throw new Error("held");
					return change();
				},
			}),
			NOW,
		);

		expect(changed).toBe(1);
		expect(waitingOf(folder, IDLE)[0]?.ready, "left for the next").toBe(true);
		expect(waitingOf(folder, "QEST-20261126-OTHER1")[0]).toMatchObject({
			ready: false,
		});
		// 3 December: a quest whose lock always failed was never swept, and
		// nothing anywhere said so.
		expect(
			JSON.parse(readFileSync(join(folder, ".swept"), "utf8")),
			"named in the sweep's mark, with why",
		).toEqual({
			at: NOW,
			session: "ME",
			unswept: [{ quest: IDLE, why: "held" }],
		});

		// 1OGSE7's round on #2694, A: a sweep that hears nobody tries no
		// quest, so it says nothing of the one the last couldn't sweep.
		await sweepWaits(sweep([]), NOW + SWEEP_EVERY_MS);
		expect(
			JSON.parse(readFileSync(join(folder, ".swept"), "utf8")),
			"a sweep that tries nothing keeps the list",
		).toEqual({
			at: NOW + SWEEP_EVERY_MS,
			session: "ME",
			unswept: [{ quest: IDLE, why: "held" }],
		});

		await sweepWaits(sweep(elsewhere), NOW + 2 * SWEEP_EVERY_MS);
		expect(
			JSON.parse(readFileSync(join(folder, ".swept"), "utf8")),
			"a sweep that sweeps it names none",
		).toEqual({ at: NOW + 2 * SWEEP_EVERY_MS, session: "ME" });
		expect(waitingOf(folder, IDLE)[0]).toMatchObject({ ready: false });
	});

	// Council 000016, E: what is written under the lock is read under it,
	// so an item added since the unlocked read is kept.
	it("reads a quest's file again under its lock before writing it", async () => {
		addWaiting(folder, item({ quest: IDLE }));
		const elsewhere = [presence({ session: "ME", quest: LIVE })];

		await sweepWaits(
			sweep(elsewhere, [], {
				locked: (_quest, change) => {
					addWaiting(
						folder,
						item({ quest: IDLE, id: "meanwhile", doneWhen: { check: "true" } }),
					);
					return change();
				},
			}),
			NOW,
		);

		expect(waitingOf(folder, IDLE).map((one) => one.id)).toEqual([
			"approve",
			"meanwhile",
		]);
	});

	it("changes nothing, and takes no lock, where all stands", async () => {
		addWaiting(folder, item({ owner: { session: "ME", address: "ME" } }));
		const locked: string[] = [];

		expect(
			await sweepWaits(
				sweep([presence({ session: "ME", quest: LIVE })], [], {
					locked: (quest, change) => {
						locked.push(quest);
						return change();
					},
				}),
				NOW,
			),
		).toBe(0);
		expect(locked).toEqual([]);
	});
});
