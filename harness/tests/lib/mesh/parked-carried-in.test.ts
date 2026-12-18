/**
 * Parked peers: which messages carried in from another machine start
 * a parked peer here again, and what judging one reads.
 */

import { describe, expect, it } from "vitest";
import { MOST_HOLD_MS } from "../../../lib/mesh/lease.ts";
import { parkedAmong, wakeForCarriedIn } from "../../../lib/mesh/parked.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { message, nothing, parked } from "./support/parked.ts";

/** An hour, in milliseconds. */
const HOUR_MS = 60 * 60 * 1000;

describe("waking a parked peer for a message carried in", () => {
	const here: Presence = {
		...parked,
		session: "s-here",
		addresses: ["80ECO2"],
		state: "listening",
	};
	const elsewhere: Presence = { ...here, machine: "kestrel" };
	const unread = () => undefined;

	/** The sessions woken for the question, with the sender as given. */
	function wokenFor(
		sender: Presence | undefined,
		handed: (addresses: readonly string[]) => string | undefined = unread,
	): [string, string][] {
		const asked: [string, string][] = [];
		wakeForCarriedIn(
			message(),
			[parked],
			() => (sender ? [parked, sender] : [parked]),
			nothing,
			(session) => session === "s-parked",
			(session, id) => asked.push([session, id]),
			handed,
		);
		return asked;
	}

	it("wakes it for a question from a session on another machine", () => {
		expect(wokenFor(elsewhere)).toEqual([["s-parked", "2-80ECO2-1-aaaa"]]);
	});

	it("wakes it for a question from a sender this machine doesn't know", () => {
		expect(wokenFor(undefined)).toEqual([["s-parked", "2-80ECO2-1-aaaa"]]);
	});

	it("leaves a question from this machine to its sender, who woke it already", () => {
		expect(wokenFor(here)).toEqual([]);
	});

	it("passes over a peer already handed the message, or one after it", () => {
		for (const last of ["2-80ECO2-1-aaaa", "3-WCJQSG-1-bbbb"]) {
			const handed = (addresses: readonly string[]) =>
				addresses.includes("85PKB2") ? last : undefined;
			expect(wokenFor(elsewhere, handed), last).toEqual([]);
		}
		const before = (addresses: readonly string[]) =>
			addresses.includes("85PKB2") ? "1-WCJQSG-1-cccc" : undefined;
		expect(wokenFor(elsewhere, before)).toEqual([
			["s-parked", "2-80ECO2-1-aaaa"],
		]);
	});

	it("reads a peer's marker only when the message would wake it", () => {
		const read: string[][] = [];
		wakeForCarriedIn(
			message({ intent: "fyi" }),
			[parked],
			() => [parked, elsewhere],
			nothing,
			() => true,
			() => undefined,
			(addresses) => {
				read.push([...addresses]);
				return undefined;
			},
		);
		expect(read).toEqual([]);
	});

	it("judges a hold at the clock, so one that lapsed on the way wakes nobody", () => {
		const judged = (at: string) => {
			const asked: string[] = [];
			wakeForCarriedIn(
				message({ intent: "hold", at }),
				[parked],
				() => [parked, elsewhere],
				nothing,
				(session) => session === "s-parked",
				(session) => asked.push(session),
				unread,
			);
			return asked;
		};
		// Sent an hour past the longest a hold lasts: live at its own
		// time and lapsed now.
		const lapsed = new Date(Date.now() - MOST_HOLD_MS - HOUR_MS);
		expect(
			judged(lapsed.toISOString()),
			"a hold that lapsed on the way woke",
		).toEqual([]);
		expect(judged(new Date().toISOString())).toEqual(["s-parked"]);
	});

	it("lets a finding from another machine wait, though an old presence names it as the sender's orchestrator", () => {
		const led = { ...elsewhere, orchestratedBy: "85PKB2" } as Presence;
		const woken = wakeForCarriedIn(
			message({ intent: "finding" }),
			[parked],
			() => [parked, led],
			nothing,
			(session) => session === "s-parked",
			() => undefined,
			unread,
		);
		expect(woken).toEqual([]);
	});

	it("lets an fyi from another machine wait, as its sender's would", () => {
		const asked: string[] = [];
		wakeForCarriedIn(
			message({ intent: "fyi" }),
			[parked],
			() => [parked, elsewhere],
			nothing,
			() => true,
			(session) => asked.push(session),
			unread,
		);
		expect(asked).toEqual([]);
	});

	// 7 December, from a profile of an idle session: every message
	// landing on a machine had every running session read every
	// presence, a stat of each and a parse of each one rewritten
	// since, which was the most an idle session did.
	describe("reads every presence only where the message reaches a parked peer", () => {
		/**
		 * Who was woken for a message to `to`, and how often all were
		 * read, on a machine where a marker names each of `marked`.
		 */
		function judged(to: string[], marked: readonly Presence[] = [parked]) {
			let read = 0;
			const woken = wakeForCarriedIn(
				message({ to }),
				marked,
				() => {
					read += 1;
					return [...marked, elsewhere];
				},
				nothing,
				(session) =>
					marked.some(
						(one) => one.state === "parked" && one.session === session,
					),
				() => undefined,
				unread,
			);
			return { woken, read };
		}

		it("reads none for a message to somebody else", () => {
			expect(judged(["@WCJQSG"])).toEqual({ woken: [], read: 0 });
		});

		it("reads none where nobody is parked", () => {
			expect(judged(["@85PKB2"], [])).toEqual({ woken: [], read: 0 });
		});

		it("reads none where the one a marker names says it runs again", () => {
			const awake: Presence = { ...parked, state: "listening" };
			expect(judged(["@85PKB2"], [awake])).toEqual({ woken: [], read: 0 });
		});

		it("reads them once for a message to a parked peer, and wakes it", () => {
			expect(judged(["@85PKB2"])).toEqual({ woken: ["s-parked"], read: 1 });
		});

		it("reads them for a message to a group a parked peer is in", () => {
			expect(judged(["#quest/wcjqsg"]).read).toEqual(1);
		});
	});

	// 18 December, from a profile of a resting session beside 45 parked
	// peers that hear a repository's group: each landing line there read
	// every presence to find its sender, 2 processor seconds an hour,
	// though a line that asks nothing wakes nobody whoever sent it.
	describe("reads every presence only once a parked peer would be woken", () => {
		/** Who was woken for the message, and how often all were read. */
		function judged(
			over: Parameters<typeof message>[0],
			handed: (addresses: readonly string[]) => string | undefined = unread,
			asleep: Presence = parked,
		) {
			let read = 0;
			const woken = wakeForCarriedIn(
				message(over),
				[asleep],
				() => {
					read += 1;
					return [asleep, elsewhere];
				},
				nothing,
				(session) => session === "s-parked",
				() => undefined,
				handed,
			);
			return { woken, read };
		}

		it("reads none for news that reaches a parked peer, in its group or at its home", () => {
			for (const to of [["#quest/wcjqsg"], ["@85PKB2"]]) {
				expect(judged({ intent: "fyi", to }), to[0]).toEqual({
					woken: [],
					read: 0,
				});
			}
		});

		it("reads none for a question the parked peer was handed already", () => {
			expect(judged({}, () => "2-80ECO2-1-aaaa")).toEqual({
				woken: [],
				read: 0,
			});
		});

		it("reads none for a question to a peer that parked paused", () => {
			expect(judged({}, unread, { ...parked, paused: true })).toEqual({
				woken: [],
				read: 0,
			});
		});

		it("reads them once however many parked peers the message would wake", () => {
			const second: Presence = { ...parked, session: "s-second" };
			let read = 0;
			const woken = wakeForCarriedIn(
				message({ to: ["#quest/wcjqsg"] }),
				[parked, second],
				() => {
					read += 1;
					return [parked, second, elsewhere];
				},
				nothing,
				() => true,
				() => undefined,
				unread,
			);
			expect({ woken, read }).toEqual({
				woken: ["s-parked", "s-second"],
				read: 1,
			});
		});
	});
});

describe("the presences a landing is judged against first", () => {
	const other: Presence = {
		...parked,
		session: "s-other",
		addresses: ["WCJQSG"],
		state: "listening",
	};

	/** A machine's presences, counting each way they are asked. */
	function presences(known: readonly Presence[]) {
		const asked: { of: string[]; all: number } = { of: [], all: 0 };
		return {
			asked,
			of(session: string) {
				asked.of.push(session);
				return known.find((one) => one.session === session);
			},
			all() {
				asked.all += 1;
				return [...known];
			},
		};
	}

	it("reads those of the sessions a marker names, and no other", () => {
		const here = presences([parked, other]);
		expect(parkedAmong(here, () => ["s-parked"])).toEqual([parked]);
		expect(here.asked).toEqual({ of: ["s-parked"], all: 0 });
	});

	it("passes over a marker whose session has no presence", () => {
		const here = presences([other]);
		expect(parkedAmong(here, () => ["s-parked", "s-other"])).toEqual([other]);
	});

	// A host answers every presence from memory, and a listing of the
	// markers there would be a read of the disk on its thread.
	it("takes all of them where no markers are to be listed", () => {
		const here = presences([parked, other]);
		expect(parkedAmong(here, undefined)).toEqual([parked, other]);
		expect(here.asked).toEqual({ of: [], all: 1 });
	});
});
