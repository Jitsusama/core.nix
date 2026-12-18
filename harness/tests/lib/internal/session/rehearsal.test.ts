/**
 * A session learns from its node, and from nothing else, that it was
 * started as a rehearsal; what each road to the person then answers;
 * and what its wants and its log entries say.
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forgetNoPerson,
	learnNoPerson,
	NO_PERSON,
} from "../../../../lib/internal/session/no-person.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	REHEARSAL,
	reachesNoPerson,
	rehearsalGate,
	rehearsalHere,
	rehearsalSaid,
	rehearsed,
	unreachedRefusal,
} from "../../../../lib/internal/session/rehearsal.ts";
import { installTestHost } from "../../../support/session-host.ts";

const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" };

beforeEach(() => {
	forgetRehearsal();
	forgetNoPerson();
});

afterEach(() => {
	forgetRehearsal();
	forgetNoPerson();
});

describe("a session started as a rehearsal", () => {
	it("is none until its node says so", () => {
		expect(rehearsalHere(), "nothing learnt").toBe(false);
	});

	it("is one once its node says so, asked at the socket its machine names", async () => {
		const asked: string[] = [];

		const said = await learnRehearsal(ROOM, async (socket) => {
			asked.push(socket);
			return true;
		});

		expect(said, "what the asking answers").toBe(true);
		expect(rehearsalHere(), "what a road reads").toBe(true);
		expect(asked).toEqual(["/run/mycelium/worker.sock"]);
	});

	it("asks its node once, however many ask after", async () => {
		let asks = 0;
		const ask = async () => {
			asks += 1;
			return true;
		};

		await Promise.all([learnRehearsal(ROOM, ask), learnRehearsal(ROOM, ask)]);
		await learnRehearsal(ROOM, ask);

		expect(asks).toBe(1);
	});

	// A fault shows a row: where the word can't be learnt, its asks
	// reach the person as any session's do.
	it.each([
		["its node says nothing of it", async () => false],
		[
			"the asking fails",
			async () => {
				throw new Error("the socket closed");
			},
		],
		["its node gives no answer", async () => undefined],
	])("is none where %s", async (_why, ask) => {
		expect(await learnRehearsal(ROOM, ask), "the asking's answer").toBe(false);
		expect(rehearsalHere(), "a start like any other").toBe(false);
	});

	it("asks again where its node gave no answer, and reads the word then", async () => {
		await learnRehearsal(ROOM, async () => undefined);

		expect(
			await learnRehearsal(ROOM, async () => true),
			"the second asking's answer",
		).toBe(true);
		expect(rehearsalHere(), "what a road reads").toBe(true);
	});

	it("asks a node that never answers three times and no more", async () => {
		let asks = 0;
		const silent = async () => {
			asks += 1;
			return undefined;
		};

		for (let run = 0; run < 5; run++) await learnRehearsal(ROOM, silent);

		expect(asks, "a session's runs don't each wait on a dead node").toBe(3);
		expect(rehearsalHere(), "a start like any other").toBe(false);
	});

	it("is none where its machine names no node to ask", async () => {
		let asks = 0;

		await learnRehearsal({}, async () => {
			asks += 1;
			return true;
		});

		expect(asks, "nobody to ask").toBe(0);
		expect(rehearsalHere(), "a start like any other").toBe(false);
	});

	// The node's word either way, whatever the session was started with.
	it.each([
		["a rehearsal", "none", true, "0"],
		["none", "a rehearsal", false, "1"],
	])(
		"is %s by its node's word where what it was started with says %s",
		async (_is, _claimed, word, claim) => {
			const env = { ...ROOM, PI_REHEARSAL: claim, MYCELIUM_REHEARSAL: claim };

			await learnRehearsal(env, async () => word);

			expect(rehearsalHere(), "the node's word alone").toBe(word);
		},
	);

	it("is none where its start has no person, whatever its node says of one", async () => {
		await learnNoPerson(ROOM, async () => true);

		const said = await learnRehearsal(ROOM, async () => true);

		expect(said, "the node's word, kept").toBe(true);
		expect(rehearsalHere(), "no person is that and nothing more").toBe(false);
	});

	it("is never one under a host, which is asked nothing", async () => {
		const host = installTestHost();
		try {
			let asks = 0;
			const said = await learnRehearsal(ROOM, async () => {
				asks += 1;
				return true;
			});

			expect(said, "what the learning answers").toBe(false);
			expect(asks, "the hold is the host's").toBe(0);
			expect(rehearsalHere(), "what a road reads").toBe(false);
		} finally {
			host.dispose();
		}
	});
});

describe("what a rehearsal's roads to the person answer", () => {
	it("says a refused road reaches nobody, and where a real need goes", () => {
		const said = rehearsalSaid("shown");

		expect(said).toContain("Not shown");
		expect(said).toContain(REHEARSAL);
		expect(said).toContain("the cell that asked for this work");
	});

	it("refuses a gate in a sentence of its own, with no other way round", () => {
		const said = rehearsalGate("Send");

		expect(said).toContain("Not done: Send waits on a person's yes");
		expect(said).toContain("started as a rehearsal");
		expect(said).toContain("no other way of doing it");
	});

	it("reaches a person where the session is neither", () => {
		expect(reachesNoPerson(), "a start like any other").toBe(false);
		expect(unreachedRefusal("kept")).toBeUndefined();
	});

	it("reaches none in a rehearsal, in a rehearsal's words", async () => {
		await learnRehearsal(ROOM, async () => true);

		expect(reachesNoPerson(), "a rehearsal's roads").toBe(true);
		expect(unreachedRefusal("kept")).toBe(rehearsalSaid("kept"));
	});

	it("reaches none where there is no person, in those words first", async () => {
		await learnNoPerson(ROOM, async () => true);
		await learnRehearsal(ROOM, async () => true);

		expect(reachesNoPerson(), "both words said").toBe(true);
		expect(unreachedRefusal("kept")).toContain(NO_PERSON);
	});

	it.each([[{ done: true }], [{ withdraw: true }]])(
		"lets what only takes back what stands through, as %o",
		async (asked) => {
			await learnRehearsal(ROOM, async () => true);

			expect(unreachedRefusal("kept", asked)).toBeUndefined();
		},
	);
});

describe("what a log entry says of a rehearsal", () => {
	it("is as it was where the session is none", () => {
		expect(rehearsed({ asked: "may I?" })).toEqual({ asked: "may I?" });
	});

	it("bears the mark where it is one", async () => {
		await learnRehearsal(ROOM, async () => true);

		expect(rehearsed({ asked: "may I?" })).toEqual({
			asked: "may I?",
			rehearsal: true,
		});
	});
});
