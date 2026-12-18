/**
 * A session's looks said in its presence the moment it lays one or
 * takes one back: its own and its quest's, as the folder keeps them.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	forgetLookEnder,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import {
	looksSays,
	sayListedLooks,
	sayLookCopy,
	sayLooks,
} from "../../../extensions/mesh-workflow/looks-clock.ts";
import { LOOKS_CHECK_MS } from "../../../extensions/mesh-workflow/peer/looks.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { keepLooksClock } from "../../../extensions/mesh-workflow/peer/start-looks.ts";
import { type Host, installHost } from "../../../lib/core/session/host.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	machineAwayPath,
	readMachineWord,
} from "../../../lib/internal/away/machine.ts";
import {
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import type { HandedOn } from "../../../lib/mesh/looks/handed-on.ts";
import {
	clearLook,
	keepLookCopy,
	type Look,
	looksIn,
	pointAt,
	withdrawLook,
} from "../../../lib/mesh/looks/looks.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "looks-said-"));
});
afterEach(() => {
	withSession("S1", () => {
		forgetWants();
		forgetLookEnder();
	});
	vi.useRealTimers();
	vi.unstubAllEnvs();
	rmSync(dir, { recursive: true, force: true });
});

const shows = {
	kind: "page" as const,
	target: "https://example.test/tour",
	title: "The tour",
	why: "The tour is up.",
	ask: "Nothing, just to see.",
};

/** A peer that keeps what it is told its looks are. */
function hearing() {
	const told: (readonly Look[])[] = [];
	return {
		told,
		peer: { setLooks: (looks: readonly Look[]) => told.push(looks) },
	};
}

describe("a session saying its looks", () => {
	it("says its own and its quest's, and no other session's", () => {
		const owner = { session: "S1", quest: "Q1" };
		pointAt(dir, shows, owner, new Date());
		pointAt(
			dir,
			{ ...shows, target: "https://example.test/diff", title: "Its quest's" },
			{ session: "S5", quest: "Q1" },
			new Date(),
		);
		pointAt(
			dir,
			{ ...shows, target: "https://example.test/other", title: "Another's" },
			{ session: "S2", quest: "Q2" },
			new Date(),
		);
		const { told, peer } = hearing();

		sayLooks(peer, dir, owner);

		expect(told.map((looks) => looks.map((look) => look.title).sort())).toEqual(
			[["Its quest's", "The tour"]],
		);
	});

	it("says one taken back as it then stands, so a presence drops it", () => {
		const owner = { session: "S1" };
		pointAt(dir, shows, owner, new Date());
		withdrawLook(dir, owner, shows.kind, shows.target);
		const { told, peer } = hearing();

		sayLooks(peer, dir, owner);

		expect(told[0]?.map((look) => look.state)).toEqual(["resolved"]);
	});

	it("fails no call where its peer can't be told, since the look is already laid", () => {
		pointAt(dir, shows, { session: "S1" }, new Date());
		const peer = {
			setLooks: () => {
				throw new Error("the presence can't be written");
			},
		};

		expect(() => sayLooks(peer, dir, { session: "S1" })).not.toThrow();
	});

	// A tick lists the folder off the thread, and a tool's call can lay
	// a look and say it before that listing is said.
	it("says the folder as it stands where a tick's listing was read before a call said its own", () => {
		const owner = { session: "S1" };
		pointAt(dir, shows, owner, new Date());
		const { told, peer } = hearing();
		const listed = looksIn(dir);
		const before = looksSays(peer);
		pointAt(
			dir,
			{ ...shows, target: "https://example.test/diff", title: "Laid since" },
			owner,
			new Date(),
		);
		sayLooks(peer, dir, owner);

		const went = sayListedLooks(peer, dir, owner, listed, before);

		expect(
			told
				.at(-1)
				?.map((look) => look.title)
				.sort(),
		).toEqual(["Laid since", "The tour"]);
		expect(went.length, "and answers the reading it went by").toBe(2);
	});

	it("says a tick's listing where no call said its own meanwhile, and only the owner's of it", () => {
		const owner = { session: "S1" };
		pointAt(dir, shows, owner, new Date());
		pointAt(
			dir,
			{ ...shows, target: "https://example.test/other", title: "Another's" },
			{ session: "S2" },
			new Date(),
		);
		const { told, peer } = hearing();

		sayListedLooks(peer, dir, owner, looksIn(dir), looksSays(peer));

		expect(told.map((looks) => looks.map((look) => look.title))).toEqual([
			["The tour"],
		]);
	});

	it("leaves what was last said where the folder can't be listed, which is no word that none stands", () => {
		const blocked = join(dir, "a-file");
		writeFileSync(blocked, "no folder");
		const { told, peer } = hearing();

		sayLooks(peer, blocked, { session: "S1" });
		sayListedLooks(peer, blocked, { session: "S1" }, [], looksSays(peer));

		expect(told).toEqual([]);
	});

	it("says none where the folder holds none", () => {
		const { told, peer } = hearing();

		sayLooks(peer, join(dir, "none"), { session: "S1" });

		expect(told).toEqual([[]]);
	});
});

describe("the clock a start sets over a session's looks", () => {
	/** A mesh as far as the clock reads it, and what its peer was told. */
	function mesh() {
		const told: string[][] = [];
		const peer = {
			session: "S1",
			signature: "SSS111",
			landings: [],
			keepsHome: false,
			setLooks: (looks: readonly Look[]) => {
				told.push(looks.map((look) => look.title));
			},
		} as unknown as Peer;
		const m = {
			pi: {
				events: createEventBus(),
				on: () => undefined,
				sendMessage: () => undefined,
				exec: async () => ({ code: 0, stdout: "", stderr: "", killed: false }),
			},
			paths: {
				looks: dir,
				sessions: join(dir, "sessions"),
				quests: join(dir, "quests"),
			},
			peer,
			transport: { send: () => undefined },
			seen: new Set<string>(),
			presences: { listed: () => [], all: () => [] },
		} as unknown as MeshState;
		return { m, peer, told };
	}

	// A start, a reload and a rollover each make a peer that holds none.
	it("says the looks that stand as the session starts, before its first tick", async () => {
		pointAt(dir, shows, { session: "S1" }, new Date());
		const { m, peer, told } = mesh();

		await keepLooksClock(m, peer).first;

		expect(told).toEqual([["The tour"]]);
		clearInterval(m.looksClock);
	});

	// A rollover's looks are handed to the session off the thread as it
	// starts, and its first word of its looks is of the folder after.
	it("says them only once what the start hands it has been handed", async () => {
		const { m, peer, told } = mesh();
		let handed = (): void => undefined;
		const first = new Promise<HandedOn>((resolve) => {
			handed = () => resolve({ handed: 0, stayed: 0 });
		});

		const clock = keepLooksClock(m, peer, { first, again: () => first });
		// A real wait: long enough for a listing that waited on nothing.
		await new Promise((resolve) => setTimeout(resolve, 100));
		expect(told, "nothing is said while it is handed").toEqual([]);

		pointAt(dir, shows, { session: "S1" }, new Date());
		handed();

		await clock.first;
		expect(told).toEqual([["The tour"]]);
		clearInterval(m.looksClock);
	});

	// Joel, 11 December: an away said in a room's seat reached no other
	// machine. The seat's presence carries it, and this machine's clock
	// takes it as the machine's own word.
	it("takes as this machine's word what he said in a seat on another", async () => {
		vi.useFakeTimers();
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		rmSync(machineAwayPath(), { force: true });
		const since = new Date(Date.now() - 60_000).toISOString();
		const { m, peer } = mesh();
		Object.assign(m, {
			presences: {
				listed: () => [],
				all: () => [
					{
						session: "seat-1",
						machine: "room-a",
						person: { mark: "away", since, goal: "carry on" },
					},
				],
			},
		});
		keepLooksClock(m, peer);

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		const word = readMachineWord();
		rmSync(machineAwayPath(), { force: true });

		expect(word?.away, "with no goal").toEqual({ since });
		expect(word?.from).toEqual({ session: "seat-1", machine: "room-a", since });
	});

	it("takes a seat's word from its host's mirror where a host runs it", async () => {
		const uninstall = installHost({ kind: "pi-durable" } as unknown as Host);
		try {
			vi.useFakeTimers();
			vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
			rmSync(machineAwayPath(), { force: true });
			const since = new Date(Date.now() - 60_000).toISOString();
			const seat = {
				session: "seat-1",
				machine: "room-a",
				person: { mark: "away", since },
			};
			const { m, peer } = mesh();
			Object.assign(m, {
				presences: { listed: async () => [seat], all: () => [] },
			});
			keepLooksClock(m, peer);

			await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
			clearInterval(m.looksClock);
			const word = readMachineWord();
			rmSync(machineAwayPath(), { force: true });

			expect(word?.from).toEqual({
				session: "seat-1",
				machine: "room-a",
				since,
			});
		} finally {
			uninstall();
		}
	});

	it("reads again at the next tick where a read of what is kept throws", async () => {
		vi.useFakeTimers();
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		const { m, peer } = mesh();
		let asked = 0;
		Object.assign(m, {
			presences: {
				listed: () => [],
				all: () => {
					asked += 1;
					throw new Error("the folder can't be read");
				},
			},
		});
		keepLooksClock(m, peer);

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);

		expect(asked, "asked at each tick, the throw caught").toBe(2);
	});

	it("takes no seat's word on a room, which keeps none", async () => {
		vi.useFakeTimers();
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(dir, "worker.sock"));
		rmSync(machineAwayPath(), { force: true });
		const since = new Date(Date.now() - 60_000).toISOString();
		const { m, peer } = mesh();
		Object.assign(m, {
			presences: {
				listed: () => [],
				all: () => [
					{
						session: "seat-1",
						machine: "room-a",
						person: { mark: "away", since },
					},
				],
			},
		});
		keepLooksClock(m, peer);

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);

		expect(readMachineWord(), "a room's word").toBe(undefined);
	});

	it("says them again at each tick, as they then stand", async () => {
		vi.useFakeTimers();
		const { m, peer, told } = mesh();
		const clock = keepLooksClock(m, peer);
		// A tick that came while the first word still read would be passed over.
		await clock.first;
		pointAt(dir, shows, { session: "S1" }, new Date());

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await clock.kept();
		expect(told.at(-1)).toEqual(["The tour"]);
	});

	// What a handing on that never ends costs is the first word alone:
	// the ticks share one flight, and the wait is held outside it.
	it("says them at a tick though what the start hands it is never handed", async () => {
		vi.useFakeTimers();
		const { m, peer, told } = mesh();
		const never = new Promise<HandedOn>(() => undefined);
		const clock = keepLooksClock(m, peer, { first: never, again: () => never });
		pointAt(dir, shows, { session: "S1" }, new Date());

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await clock.kept();
		expect(told.at(-1)).toEqual(["The tour"]);
	});
});

// 12 December: on a machine whose looks cross as wants a look and its
// want ended apart, so an answered look stayed listed and a look that
// had left his list kept a row he could answer.
describe("the clock a start sets, over a look that also stands as a want", () => {
	const asking = {
		...shows,
		ask: "Keep the tour?",
		choices: ["Keep It", "Roll It Back"],
	};
	/** A look as show_person lays it, whose every laying raises a want. */
	const said = {
		...asking,
		why: "",
		ask: "",
		happened: "The tour is up.",
		matters: "It is what a new reader meets first.",
		act: "Pick One",
		follows: ["It stays up.", "I take it down tonight."],
	};

	/** A mesh as far as the clock reads it, and each saying of its looks. */
	function mesh() {
		const told: string[][] = [];
		const peer = {
			session: "S1",
			signature: "SSS111",
			landings: [],
			keepsHome: false,
			setLooks: (looks: readonly Look[]) => {
				told.push(looks.map((look) => `${look.title}: ${look.state}`));
			},
		} as unknown as Peer;
		const m = {
			pi: {
				events: createEventBus(),
				on: () => undefined,
				sendMessage: () => undefined,
				exec: async () => ({ code: 0, stdout: "", stderr: "", killed: false }),
			},
			paths: {
				looks: dir,
				sessions: join(dir, "sessions"),
				quests: join(dir, "quests"),
			},
			peer,
			transport: { send: () => undefined },
			seen: new Set<string>(),
			presences: { listed: () => [], all: () => [] },
		} as unknown as MeshState;
		return { m, peer, told };
	}

	/** Raise `look` as the session's want, answering what its wants say. */
	function raisedAsWant(look: Look): WantEvent[] {
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		withSession("S1", () => {
			sessionWants().bind(bus);
			raiseLook(look, () => undefined);
		});
		return heard;
	}

	/** What the session's wants say from now on. */
	function wantsHeard(): WantEvent[] {
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		withSession("S1", () => sessionWants().bind(bus));
		return heard;
	}

	// A new pi on the same session holds no want: on 13 December a look
	// with choices stood on his list for fifteen minutes that no session
	// held, after its session began itself again.
	it("raises again at a start, on a worker machine, the look its session laid that no want stands for", async () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(dir, "worker.sock"));
		const at = new Date("2026-12-13T08:29:09.000Z");
		const look = pointAt(dir, said, { session: "S1" }, at);
		const other = { ...said, target: "https://example.test/other" };
		pointAt(dir, { ...other, title: "Another's" }, { session: "S2" }, at);
		const heard = wantsHeard();
		const { m, peer } = mesh();
		const sent: string[] = [];
		Object.assign(m.pi, {
			sendMessage: (message: { content: string }) => sent.push(message.content),
		});

		await keepLooksClock(m, peer).first;

		expect(heard.at(-1), "since it was laid").toMatchObject({
			kind: "approval",
			said: "Look: The tour",
			since: at.toISOString(),
		});
		clearInterval(m.looksClock);
		expect(heard.length, "its own alone, said once").toBe(1);
		withSession("S1", () =>
			sessionWants().answer?.(wantId("approval", at.toISOString()), {
				value: "Keep It",
			}),
		);
		expect(sent, "the pick told by this start").toEqual([
			`The person picked "Keep It" on the look "The tour" (${look.target}).`,
		]);
		expect(looksIn(dir).map((held) => held.how)).toContain("answered: Keep It");
	});

	// A look that never had a want, or no longer stands, would be his row
	// for nothing, and one record no pi can raise must cost the rest none.
	it("raises at a start only its own that stand with their want lost, oldest first, past a record it can't raise", async () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(dir, "worker.sock"));
		const quest = "QEST-20261213-AAAAAA";
		mkdirSync(join(dir, "sessions"));
		writeFileSync(join(dir, "sessions", "S1.json"), JSON.stringify({ quest }));
		const own = { session: "S1", quest };
		const at = (minute: number) => new Date(Date.UTC(2026, 11, 13, 8, minute));
		const to = (title: string) => ({
			...said,
			target: `https://example.test/${title}`,
			title,
		});
		const place = {
			quest,
			path: "attachments/notes.md",
			sha256: "a".repeat(64),
		};
		const first = pointAt(dir, to("first"), own, at(1));
		const notes = { ...to("file"), kind: "file" as const, target: "/notes.md" };
		keepLookCopy(dir, pointAt(dir, notes, own, at(2)), place);
		// None of these: its quest's, one laid with no want, one taken
		// back, one past its time, one opened that asks nothing back.
		pointAt(dir, to("another's"), { session: "S2", quest }, at(3));
		const parked = {
			kind: "terminal" as const,
			target: "S1",
			thread: "parked",
		};
		pointAt(dir, { ...asking, ...parked }, own, at(3));
		pointAt(dir, to("gone"), own, at(3));
		withdrawLook(dir, own, "page", to("gone").target);
		const seen = { ...to("seen"), act: "Just See", choices: [], follows: [] };
		pointAt(dir, seen, own, new Date(Date.now() - 3 * 24 * 60 * 60 * 1000));
		const record = (id: string, over: object) =>
			writeFileSync(
				join(dir, `${id}.json`),
				JSON.stringify({ ...first, id, target: to(id).target, ...over }),
			);
		record("read", { state: "opened", choices: [], wants: {} });
		record("torn", { at: at(0).toISOString(), thread: 7 });
		const heard = wantsHeard();
		const { m, peer } = mesh();

		await keepLooksClock(m, peer).first;

		expect(heard.length).toBe(2);
		clearInterval(m.looksClock);
		expect(
			heard.map((want) => [
				want.said,
				"since" in want ? want.since : undefined,
				"ask" in want ? want.ask?.look?.copy : undefined,
			]),
			"the file's by the place its record keeps, with no file read",
		).toEqual([
			["Look: first", at(1).toISOString(), undefined],
			["Look: file", at(1).toISOString(), place],
		]);
		// A look that asks nothing waits beneath those that ask, unsaid.
		const pick = () => {
			const top = heard.at(-1);
			const shown = top && "since" in top ? top : undefined;
			withSession("S1", () =>
				sessionWants().answer?.(
					wantId("approval", shown?.since ?? ""),
					{ value: "Keep It" },
					shown?.ask?.raised,
				),
			);
		};
		pick();
		pick();
		expect(heard.at(-1)?.said, "none stood beneath the two").toBeNull();
	});

	it("raises none where the look's want stands already, as after a reload, nor where a launcher reads the folder", async () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		const look = pointAt(dir, said, { session: "S1" }, new Date());
		const heard = wantsHeard();
		const { m, peer, told } = mesh();

		await keepLooksClock(m, peer).first;
		expect(told.length).toBe(1);
		clearInterval(m.looksClock);
		expect(heard, "a launcher reads the folder").toEqual([]);

		vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(dir, "worker.sock"));
		withSession("S1", () => raiseLook(look, () => undefined));
		await keepLooksClock(m, peer).first;
		expect(told.length).toBe(2);
		clearInterval(m.looksClock);
		expect(heard.length, "said once, by the load that raised it").toBe(1);
	});

	it("ends the look he picked on through that start's peer, saying its looks then", () => {
		const { m, peer, told } = mesh();
		keepLooksClock(m, peer);
		clearInterval(m.looksClock);
		const look = pointAt(dir, asking, { session: "S1" }, new Date());
		const heard = raisedAsWant(look);
		const standing = heard.at(-1);
		if (!(standing && "since" in standing)) throw new Error("none stands");

		withSession("S1", () =>
			sessionWants().answer?.(wantId("approval", standing.since), {
				value: "Keep It",
			}),
		);

		expect(looksIn(dir).map((held) => held.how)).toEqual(["answered: Keep It"]);
		expect(told.at(-1)).toEqual(["The tour: resolved"]);
	});

	// A shared host runs many sessions, and a clock's tick stands in none.
	it("ends a picked look and lowers a gone one's want where a host runs it", async () => {
		const uninstall = installHost({ kind: "pi-durable" } as unknown as Host);
		try {
			vi.useFakeTimers();
			const { m, peer } = mesh();
			const clock = keepLooksClock(m, peer);
			await clock.first;
			const picked = pointAt(dir, asking, { session: "S1" }, new Date());
			const first = raisedAsWant(picked).at(-1);
			if (!(first && "since" in first)) throw new Error("none stands");
			withSession("S1", () =>
				sessionWants().answer?.(wantId("approval", first.since), {
					value: "Keep It",
				}),
			);
			const gone = pointAt(
				dir,
				{ ...asking, target: "https://example.test/other" },
				{ session: "S1" },
				new Date(),
			);
			const heard = raisedAsWant(gone);
			clearLook(dir, gone.id);

			await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
			clearInterval(m.looksClock);
			vi.useRealTimers();

			expect(looksIn(dir).map((held) => held.how)).toContain(
				"answered: Keep It",
			);
			await clock.kept();
			expect(heard.at(-1)).toEqual({ kind: "approval", said: null });
		} finally {
			withSession("S1", () => {
				forgetWants();
				forgetLookEnder();
			});
			uninstall();
		}
	});

	it("lowers at its tick the want of a look that left his list another way", async () => {
		vi.useFakeTimers();
		const { m, peer } = mesh();
		const clock = keepLooksClock(m, peer);
		await clock.first;
		const look = pointAt(dir, asking, { session: "S1" }, new Date());
		const heard = raisedAsWant(look);
		clearLook(dir, look.id);

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await clock.kept();
		expect(heard.at(-1)).toEqual({ kind: "approval", said: null });
	});

	// A parked question folds into a terminal look's place, raising no
	// want: its ending is not the ending of the look the want asks about.
	it("leaves at its tick the want of a look whose record ended as another showing", async () => {
		vi.useFakeTimers();
		const { m, peer } = mesh();
		const clock = keepLooksClock(m, peer);
		await clock.first;
		const look = pointAt(dir, shows, { session: "S1" }, new Date());
		const heard = raisedAsWant(look);
		const again = pointAt(
			dir,
			{ ...shows, title: "Pointed at again" },
			{ session: "S1" },
			new Date(),
		);
		clearLook(dir, again.id);
		// One that asks, said above the first, and ended as itself: its
		// want going says the tick lowered.
		const other = { ...asking, target: "https://example.test/other" };
		const ended = pointAt(
			dir,
			{ ...other, title: "Ended as itself" },
			{ session: "S1" },
			new Date(),
		);
		withSession("S1", () => raiseLook(ended, () => undefined));
		clearLook(dir, ended.id);
		expect(heard.at(-1)).toMatchObject({ said: "Look: Ended as itself" });

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await clock.kept();
		expect(heard.at(-1), "the tick lowered").not.toMatchObject({
			said: "Look: Ended as itself",
		});
		expect(again.raised, "another showing").not.toBe(look.raised);
		expect(heard.at(-1), "the want of the first showing").toMatchObject({
			said: "Look: The tour",
		});
	});
});

describe("a session saying where a look's whole file is kept", () => {
	const copy = {
		quest: "QEST-20261211-AB12CD",
		path: "attachments/looks/0123456789ab-plan.md",
		sha256: "a".repeat(64),
	};

	it("keeps it on the look's record and says its looks again", () => {
		const owner = { session: "S1", quest: "Q1" };
		const look = pointAt(
			dir,
			{ ...shows, kind: "file", target: "/work/plan.md", title: "The plan" },
			owner,
			new Date(),
		);
		const { told, peer } = hearing();
		const before = looksSays(peer);

		sayLookCopy(peer, dir, owner, look, copy);

		expect(told).toEqual([[{ ...look, copy }]]);
		expect(looksIn(dir)).toEqual([{ ...look, copy }]);
		expect(looksSays(peer), "times its looks were said").toBe(before + 1);
	});

	it("says its looks as they stand where the look changed meanwhile", () => {
		const owner = { session: "S1", quest: "Q1" };
		const look = pointAt(dir, shows, owner, new Date());
		withdrawLook(dir, owner, shows.kind, shows.target);
		const { told, peer } = hearing();

		sayLookCopy(peer, dir, owner, look, copy);

		expect(
			told.at(-1)?.some((one) => "copy" in one),
			"a copy said",
		).toBe(false);
	});
});
