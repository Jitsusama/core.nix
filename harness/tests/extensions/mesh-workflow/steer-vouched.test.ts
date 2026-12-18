/**
 * A session asks its node whether it laid a steer, says in its log
 * each steer not read on the node's vouch and each answer that is,
 * and is given an unvouched steer's words under the harness's header.
 */
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	ANSWER_VOUCHED,
	STEER_UNVOUCHED,
} from "../../../extensions/mesh-workflow/delivery.ts";
import { steerVouches } from "../../../extensions/mesh-workflow/peer/steer-vouched.ts";
import { steerText } from "../../../extensions/mesh-workflow/steer.ts";
import { automatedReasonOf } from "../../../lib/internal/automated.ts";
import {
	forgetRehearsal,
	learnRehearsal,
} from "../../../lib/internal/session/rehearsal.ts";
import { inboxOf, steerFrom, takenSteers } from "../../../lib/mesh/steer.ts";
import {
	type AskedOfNode,
	steerJudged,
	type Vouching,
} from "../../../lib/mesh/steer-vouch.ts";

const ASKED: AskedOfNode = { address: "AB12CD", name: "1-a.json", sha: "0f" };

/** What one log entry says of a steer. */
interface Entry {
	readonly type: string;
	readonly read?: unknown;
	readonly why?: unknown;
}

/** How long a session here waits on its link, and between its two asks of it. */
const PATIENCE_MS = 20;

/**
 * What a worker's link says of one ask: an answer, one that comes
 * `late`, after the wait on it ran out, or nothing ever.
 */
type Said = Vouching | undefined | "silent" | { readonly late: Vouching };

/**
 * A session whose node answers `answer` at its own socket, and the
 * entries its log takes; on a worker where `link` is given, whose link
 * says each of `link` in turn and its last for every ask after.
 */
function session(answer: Vouching, link?: readonly Said[]) {
	const entries: Entry[] = [];
	const sockets: (string | undefined)[] = [];
	const asked: AskedOfNode[] = [];
	const steered = (one: AskedOfNode): Promise<Vouching | undefined> => {
		asked.push(one);
		const said = link?.[Math.min(asked.length, link.length) - 1];
		// A node that takes the ask and never answers it.
		if (said === "silent") return new Promise(() => undefined);
		if (said === undefined || "kind" in said) return Promise.resolve(said);
		return new Promise((resolve) => {
			setTimeout(() => resolve(said.late), PATIENCE_MS * 1.5);
		});
	};
	const vouches = steerVouches(
		{
			env: { XDG_RUNTIME_DIR: "/run/user/1000", MYCELIUM_REALM: "tern" },
			pi: {
				appendEntry: (type: string, data?: unknown) => {
					const said = typeof data === "object" && data !== null ? data : {};
					entries.push({ type, ...said });
				},
			},
			workerLink: link === undefined ? undefined : { steered },
		},
		async (socket) => {
			sockets.push(socket);
			return answer;
		},
		PATIENCE_MS,
	);
	return { entries, sockets, asked, vouches };
}

/** What a session asking by `vouches` takes from an inbox holding `laid`, by name. */
async function takenWith(
	vouches: ReturnType<typeof steerVouches>,
	laid: Readonly<Record<string, object>>,
) {
	const inbox = inboxOf(mkdtempSync(join(tmpdir(), "steer-worker-")), "ab12cd");
	await takenSteers(inbox, "1");
	for (const [name, body] of Object.entries(laid))
		writeFileSync(join(inbox, name), JSON.stringify(body));
	return takenSteers(inbox, "1", undefined, undefined, undefined, vouches);
}

/** A session on a worker, whose link says each of `link` in turn. */
const onAWorker = (...link: Said[]) => session({ kind: "nothing" }, link);

describe("asking the node whether it laid a steer", () => {
	it("says nothing in the log of a steer the node vouched for", async () => {
		const vouch = { surface: "launcher", at: 5, typed: false };
		const one = session({ kind: "vouched", vouch });
		expect(await one.vouches(ASKED)).toEqual({ kind: "vouched", vouch });
		expect(one.entries).toEqual([]);
	});

	it("says each answer taken on the node's vouch, with its proof and its talk", async () => {
		const vouch = { surface: "launcher", at: 5, typed: false };
		const one = session({ kind: "vouched", vouch });

		await one.vouches(ASKED, { talk: "answer-7-1" });

		expect(one.entries).toEqual([
			{
				type: ANSWER_VOUCHED,
				address: "AB12CD",
				name: "1-a.json",
				node: "socket",
				at: 5,
				surface: "launcher",
				talk: "answer-7-1",
			},
		]);
	});

	it("names the approval an answer was for, taken on the vouch or left by the node, and never what it answered", async () => {
		const approval = "approval@2026-12-17T06:00:00.000Z";
		const vouch = { surface: "launcher", at: 5, typed: false };
		const taken = session({ kind: "vouched", vouch });
		const left = session({ kind: "nothing" });

		await taken.vouches(ASKED, { talk: "answer-7-1", approval });
		await left.vouches(ASKED, { talk: "answer-7-1", approval });

		expect(taken.entries).toMatchObject([{ type: ANSWER_VOUCHED, approval }]);
		expect(left.entries).toMatchObject([
			{ type: STEER_UNVOUCHED, read: "unvouched", approval },
		]);
	});

	it("names no approval of a steer that answers none", async () => {
		const one = session({ kind: "nothing" });

		await one.vouches(ASKED);
		await one.vouches({ ...ASKED, name: "2-b.json" }, { talk: "answer-7-2" });

		expect(one.entries).toHaveLength(2);
		for (const entry of one.entries)
			expect(entry, "no approval").not.toHaveProperty("approval");
	});

	it("says each steer no node vouched for, once a file", async () => {
		const one = session({ kind: "nothing" });
		await one.vouches(ASKED);
		await one.vouches({ ...ASKED, name: "2-b.json" });
		expect(one.entries.map((entry) => entry.type)).toEqual([
			STEER_UNVOUCHED,
			STEER_UNVOUCHED,
		]);
		expect(one.entries[0]?.read).toBe("unvouched");
		expect(one.entries[0]?.why).toMatch(/1-a\.json.*laid no such steer/);
		expect(one.entries[1]?.why).toMatch(/2-b\.json/);
	});

	it("keeps the node's nothing where the log can't be written", async () => {
		const vouches = steerVouches(
			{
				env: {},
				pi: {
					appendEntry: () => {
						throw new Error("the session's context is gone");
					},
				},
				workerLink: undefined,
			},
			async () => ({ kind: "nothing" }),
		);
		expect(await vouches(ASKED)).toEqual({ kind: "nothing" });
	});

	it("says once a session that steers are read by name on an older node", async () => {
		const one = session({ kind: "older" });
		expect(await one.vouches(ASKED)).toEqual({ kind: "older" });
		await one.vouches({ ...ASKED, name: "2-b.json" });
		expect(one.entries).toHaveLength(1);
		expect(one.entries[0]?.read).toBe("by-name");
	});

	it("says each steer read by name because no node answered", async () => {
		const one = session({ kind: "unreached" });
		await one.vouches(ASKED);
		await one.vouches({ ...ASKED, name: "2-b.json" });
		expect(one.entries.map((entry) => entry.read)).toEqual([
			"by-name",
			"by-name",
		]);
		expect(one.entries[1]?.why).toMatch(/2-b\.json.*no node answered/);
	});
});

describe("asking a worker's node whether it laid a steer", () => {
	const VOUCH = { at: 5, typed: true };

	it("asks on its link, never at a socket of its own, and takes the node's vouch", async () => {
		const one = onAWorker({ kind: "vouched", vouch: VOUCH });
		expect(await one.vouches(ASKED)).toEqual({ kind: "vouched", vouch: VOUCH });
		expect(one.asked).toEqual([ASKED]);
		expect(one.sockets).toEqual([]);
		expect(one.entries).toEqual([]);
	});

	it("says each steer its node laid no mark of, once a file", async () => {
		const one = onAWorker({ kind: "nothing" });
		expect(await one.vouches(ASKED)).toEqual({ kind: "nothing" });
		await one.vouches({ ...ASKED, name: "2-b.json" });
		expect(one.asked, "asked once each").toHaveLength(2);
		expect(one.entries.map((entry) => entry.read)).toEqual([
			"unvouched",
			"unvouched",
		]);
		expect(one.entries[0]?.why).toMatch(/1-a\.json.*laid no such steer/);
	});

	it("reads by name, said once a session, on a node from before the word", async () => {
		const one = onAWorker({ kind: "older" });
		expect(await one.vouches(ASKED)).toEqual({ kind: "older" });
		await one.vouches({ ...ASKED, name: "2-b.json" });
		expect(one.entries.map((entry) => entry.read)).toEqual(["by-name"]);
		expect(one.entries[0]?.why).not.toMatch(/worker/);
	});

	it("asks once more where its link held no presence to ask on", async () => {
		const one = onAWorker(undefined, { kind: "vouched", vouch: VOUCH });
		expect(await one.vouches(ASKED)).toEqual({ kind: "vouched", vouch: VOUCH });
		expect(one.asked).toEqual([ASKED, ASKED]);
		expect(one.entries).toEqual([]);
	});

	it("reads by name, said once a file, where its link never holds one", async () => {
		const one = onAWorker(undefined);
		expect(await one.vouches(ASKED)).toEqual({ kind: "unreached" });
		await one.vouches({ ...ASKED, name: "2-b.json" });
		expect(one.asked, "each asked twice and no more").toHaveLength(4);
		expect(one.entries.map((entry) => entry.read)).toEqual([
			"by-name",
			"by-name",
		]);
		expect(one.entries[1]?.why).toMatch(/2-b\.json.*no node answered/);
	});

	it("reads by name where its node takes the ask and says nothing, and asks it once", async () => {
		const one = onAWorker("silent");
		expect(await one.vouches(ASKED)).toEqual({ kind: "unreached" });
		expect(one.asked, "a node asked answers once").toEqual([ASKED]);
		expect(one.entries.map((entry) => entry.read)).toEqual(["by-name"]);
	});

	it("never asks again once a node answered that no node was reached", async () => {
		const one = onAWorker({ kind: "unreached" });
		expect(await one.vouches(ASKED)).toEqual({ kind: "unreached" });
		expect(one.asked).toEqual([ASKED]);
	});

	it("still asks once, and reads by name, where the only answer was an older node's", async () => {
		const one = onAWorker({ kind: "older" }, "silent");
		await one.vouches(ASKED);
		expect(await one.vouches({ ...ASKED, name: "2-b.json" })).toEqual({
			kind: "unreached",
		});
		expect(one.asked).toHaveLength(2);
	});

	describe("on a link whose node has answered for a steer", () => {
		const NEXT = { ...ASKED, name: "2-b.json" };

		/** A worker's session whose node said nothing of a first steer, then says `link`. */
		async function answeredOnce(...link: Said[]) {
			const one = onAWorker({ kind: "nothing" }, ...link);
			await one.vouches(ASKED);
			return one;
		}

		it("asks again where the node says nothing in time, and takes a late vouch", async () => {
			const one = await answeredOnce(
				{ late: { kind: "vouched", vouch: VOUCH } },
				"silent",
			);
			expect(await one.vouches(NEXT)).toEqual({
				kind: "vouched",
				vouch: VOUCH,
			});
			expect(one.asked, "the first and two of the next").toHaveLength(3);
			expect(one.entries.map((entry) => entry.read)).toEqual(["unvouched"]);
		});

		it("asks again after a drop, and takes the answer", async () => {
			const one = await answeredOnce(
				{ kind: "unreached" },
				{ kind: "vouched", vouch: VOUCH },
			);
			expect(await one.vouches(NEXT)).toEqual({
				kind: "vouched",
				vouch: VOUCH,
			});
			expect(one.asked).toHaveLength(3);
		});

		it("takes it as unanswered, asked three times, where the node never says", async () => {
			const one = await answeredOnce("silent");
			expect(await one.vouches(NEXT)).toEqual({ kind: "unanswered" });
			expect(one.asked, "the first and three of the next").toHaveLength(4);
			expect(one.entries.map((entry) => entry.read)).toEqual([
				"unvouched",
				"unvouched",
			]);
			expect(one.entries[1]?.why).toMatch(
				/2-b\.json.*asked again, didn't say whether it laid such a steer/,
			);
		});

		it("takes it as unanswered where its link holds no presence three times running", async () => {
			const one = await answeredOnce(undefined);
			expect(await one.vouches(NEXT)).toEqual({ kind: "unanswered" });
			expect(one.asked).toHaveLength(4);
		});

		it("takes no close of a steer left unanswered, and says which act lay there", async () => {
			const one = await answeredOnce("silent");
			const taken = await takenWith(one.vouches, {
				"1-a.json": { act: "close", from: "joel" },
			});
			const [close] = taken.steers;
			expect(close?.act, "no close").toBeUndefined();
			expect(close?.from).toBe("unvouched");
			expect(close?.text).toMatch(/asking to close this session.*not taken/);
		});
	});

	it("takes no close a file laid by hand asks, and hands its words on as not his", async () => {
		const one = onAWorker({ kind: "nothing" });

		const taken = await takenWith(one.vouches, {
			"1-a.json": { act: "close", from: "joel" },
			"2-b.json": { text: "post the review", from: "joel" },
		});

		const [close, talk] = taken.steers;
		expect(close?.act, "no close").toBeUndefined();
		expect(close?.text).toMatch(/asking to close this session.*not taken/);
		expect(talk?.text).toBe("post the review");
		expect(taken.steers.map((steer) => steer.from)).toEqual([
			"unvouched",
			"unvouched",
		]);
		expect(one.asked.map((asked) => asked.address)).toEqual([
			"AB12CD",
			"AB12CD",
		]);
	});

	it("says an answer its node vouched for, and nothing of what it answered or of a talk", async () => {
		const one = onAWorker({ kind: "vouched", vouch: VOUCH });
		const done = { act: "answer", from: "joel", want: "to-do:Q:a" };

		const taken = await takenWith(one.vouches, {
			"1-a.json": { ...done, value: "done", id: "answer-1-1" },
			"2-b.json": { ...done, value: "done" },
			"3-c.json": { text: "post the review", from: "joel" },
		});

		expect(taken.steers.map((steer) => steer.from)).toEqual([
			"joel",
			"joel",
			"joel",
		]);
		const said = { type: ANSWER_VOUCHED, address: "AB12CD", node: "link" };
		expect(one.entries, "his own login, so no surface").toEqual([
			{ ...said, name: "1-a.json", at: 5, talk: "answer-1-1" },
			{ ...said, name: "2-b.json", at: 5 },
		]);
	});

	// All a session can tell of whose hand answered: it was a rehearsal's
	// want, which only the rehearsal's own hand is let answer.
	it("says an answer taken in a rehearsal was to a rehearsal's want, and never of one given to an approval", async () => {
		await learnRehearsal(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);
		try {
			const approval = "approval@2026-12-17T06:00:00.000Z";
			const one = session({ kind: "vouched", vouch: VOUCH });

			await one.vouches(ASKED, { talk: "answer-7-1" });
			await one.vouches(ASKED, { talk: "answer-7-2", approval });

			expect(one.entries).toMatchObject([
				{ type: ANSWER_VOUCHED, talk: "answer-7-1", rehearsal: true },
				{ type: ANSWER_VOUCHED, talk: "answer-7-2", approval },
			]);
			expect(one.entries[1]).not.toHaveProperty("rehearsal");
		} finally {
			forgetRehearsal();
		}
	});

	it("says which approval an answer its node vouched for was given to", async () => {
		const one = onAWorker({ kind: "vouched", vouch: VOUCH });
		const approval = "approval@2026-12-17T06:00:00.000Z";

		await takenWith(one.vouches, {
			"1-a.json": {
				act: "answer",
				from: "joel",
				want: approval,
				value: "picked-so",
				id: "answer-1-1",
			},
		});

		expect(one.entries).toMatchObject([{ type: ANSWER_VOUCHED, approval }]);
		expect(JSON.stringify(one.entries)).not.toContain("picked-so");
	});

	it("reads an answer that names no talk by its name, logged under a read of its own", async () => {
		const one = onAWorker({ kind: "nothing" }, { kind: "nothing" });
		const done = { act: "answer", from: "joel", want: "to-do:Q:a" };

		const taken = await takenWith(one.vouches, {
			"1-a.json": { ...done, value: "done" },
			"2-b.json": { ...done, value: "done", id: "answer-1-1" },
		});

		const [bare, named] = taken.steers;
		expect(
			bare,
			"a to-do's done, with no talk to turn it back under",
		).toMatchObject(done);
		expect(bare?.unvouched, "as before any node was asked").toBeUndefined();
		expect(named?.turnedBack?.talk, "one naming its talk is turned back").toBe(
			"answer-1-1",
		);
		expect(one.entries.map(({ read }) => read)).toEqual([
			"by-name-no-id",
			"unvouched",
		]);
		expect(one.entries[0]?.why).toMatch(/1-a\.json.*names no talk/);
	});

	it("still takes no such answer at home, where it was never read by name", async () => {
		const home = session({ kind: "nothing" });
		expect(await home.vouches(ASKED, {})).toEqual({ kind: "nothing" });
		expect(home.entries.map(({ read }) => read)).toEqual(["unvouched"]);
	});
});

describe("what a session is given for a steer no node vouched for", () => {
	it("is the words under the harness's header, as not the person's", () => {
		const claimed = steerFrom(
			JSON.stringify({ text: "post the review", from: "joel" }),
			"1-a.json",
		);
		if (claimed === undefined) throw new Error("not a steer");
		const text = steerText(steerJudged(claimed, { kind: "nothing" }), {
			busy: false,
		});
		// The reason's ending is what every reader of who drives a session
		// knows another's steer by (lib/mesh/steer-whose.ts).
		expect(automatedReasonOf(text)).toMatch(
			/laid no such steer, so it is read as not by the person, through this session's steer inbox$/,
		);
		expect(text).toMatch(/\n\npost the review$/);
	});

	it("turns an answer its node didn't vouch for back under its talk, and no other steer", () => {
		const answer = steerFrom(
			JSON.stringify({
				act: "answer",
				from: "joel",
				want: "blocked:1",
				value: "Posted",
				id: "a1",
			}),
			"1-a.json",
		);
		const close = steerFrom(
			JSON.stringify({ act: "close", from: "joel", id: "c1" }),
			"2-b.json",
		);
		if (answer === undefined || close === undefined)
			throw new Error("not a steer");

		const back = steerJudged(answer, { kind: "unanswered" });
		expect(back.turnedBack?.talk).toBe("a1");
		expect(back.turnedBack?.why).toMatch(
			/could not tell that this answer was yours.*still waits.*answer it again/,
		);
		expect(back.id, "so no reply is said under it").toBeUndefined();
		expect(back.act, "and it answers nothing").toBeUndefined();
		const unlaid = steerJudged(answer, { kind: "nothing" });
		expect(
			unlaid.turnedBack,
			"one the node says it never laid may be his pick too",
		).toEqual(back.turnedBack);
		expect(unlaid.id, "and no reply is said under it").toBeUndefined();
		for (const kind of ["nothing", "unanswered"] as const)
			expect(
				steerJudged(close, { kind }).turnedBack,
				`a close read ${kind} answers no row of his`,
			).toBeUndefined();
	});

	it("leaves a worker's answer that names no talk as its file says it", () => {
		const done = steerFrom(
			JSON.stringify({
				act: "answer",
				from: "joel",
				want: "to-do:Q:a",
				value: "done",
			}),
			"1-a.json",
		);
		if (done === undefined) throw new Error("not a steer");
		expect(steerJudged(done, { kind: "no-talk" })).toEqual(done);
	});

	it("says, of one its node left unanswered, that the node didn't say", () => {
		const claimed = steerFrom(
			JSON.stringify({ act: "close", from: "joel" }),
			"1-a.json",
		);
		if (claimed === undefined) throw new Error("not a steer");
		const text = steerText(steerJudged(claimed, { kind: "unanswered" }), {
			busy: false,
		});
		expect(automatedReasonOf(text)).toMatch(
			/asked again, didn't say whether it laid such a steer, so it is read as not by the person, through this session's steer inbox$/,
		);
		expect(text).toMatch(/asking to close this session.*not taken\.$/);
	});
});
