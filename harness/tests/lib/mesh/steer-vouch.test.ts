/**
 * A steer that claims the person is his only on his machine's node's
 * word: which steers ask for it, what the node's answer reads as, and
 * what a steer the node didn't vouch for becomes.
 */
import { mkdtempSync, readdirSync, renameSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	inboxOf,
	type Steer,
	steerFrom,
	takenSteers,
} from "../../../lib/mesh/steer.ts";
import {
	type AskedOfNode,
	asksVouch,
	FROM_UNVOUCHED,
	steerJudged,
	steerSha,
	type Vouching,
	vouchingFrom,
} from "../../../lib/mesh/steer-vouch.ts";
import { isFromPerson } from "../../../lib/mesh/steer-who.ts";

/** The steer a file holding `body` reads as. */
function read(body: object): Steer {
	const steer = steerFrom(JSON.stringify(body), "1-a.json");
	if (steer === undefined) throw new Error("not a steer");
	return steer;
}

/** Whether a file holding `body` has the node asked, in words a failure shows. */
function asking(body: object): "asks" | "asks nothing" {
	return asksVouch(read(body)) ? "asks" : "asks nothing";
}

const VOUCHED: Vouching = {
	kind: "vouched",
	vouch: { surface: "launcher", at: 1_797_442_000_000, typed: true },
};

describe("which steers ask the node's word", () => {
	it.each([
		["his talk", { text: "fix the lock", from: "joel" }],
		["a talk naming nobody", { text: "fix the lock" }],
		["a talk the node relayed", { text: "fix the lock", from: "person" }],
		["a resume with words", { act: "resume", text: "carry on", from: "joel" }],
		["an answer", { act: "answer", want: "w1", value: "yes", from: "joel" }],
		["a close", { act: "close", from: "joel" }],
		["a carry", { act: "carry", to: "kestrel", from: "joel" }],
	])("%s asks", (_, body) => {
		expect(asking(body)).toBe("asks");
	});

	it.each([
		["a stop", { act: "stop", from: "joel" }],
		["a park", { act: "park", from: "joel" }],
		["a pause", { act: "pause", from: "joel" }],
		["a bare resume", { act: "resume", from: "joel" }],
		["a fill", { act: "fill", text: "ready", from: "joel" }],
		["a move", { act: "move", to: "pi", from: "joel" }],
		["a cell's hold", { act: "pause", from: "AB12CD" }],
		["the machine's words", { text: "no builder answers", from: "machine" }],
		["a peer's words", { text: "look at this", from: "AB12CD" }],
	])("%s asks nothing", (_, body) => {
		expect(asking(body)).toBe("asks nothing");
	});

	// Its window is not pi's, and only its person takes it back to pi's.
	it("his move to plain pi asks, of a session with no screen of pi's", () => {
		const noScreen = true;
		const asks = (body: object) =>
			asksVouch(read(body), noScreen) ? "asks" : "asks nothing";

		expect(asks({ act: "move", to: "pi", from: "joel" })).toBe("asks");
		expect(asks({ act: "move", to: "pi" }), "naming nobody").toBe("asks");
		expect(asks({ act: "move", to: "background", from: "joel" })).toBe(
			"asks nothing",
		);
		// A cell moves no session: its move is no steer at all.
		expect(
			steerFrom(
				JSON.stringify({ act: "move", to: "pi", from: "AB12CD" }),
				"1-a.json",
			),
		).toBeUndefined();
		expect(asks({ act: "stop", from: "joel" })).toBe("asks nothing");
	});
});

describe("a steer as the node's answer leaves it", () => {
	it("is his, with what the node laid, where the node vouches", () => {
		const steer = read({ act: "close", from: "joel" });
		expect(steerJudged(steer, VOUCHED)).toEqual({
			...steer,
			asked: { surface: "launcher", at: 1_797_442_000_000, typed: true },
		});
	});

	it("is read by its name, as before, where the node is from before the word", () => {
		const steer = read({ text: "fix the lock", from: "joel" });
		expect(steerJudged(steer, { kind: "older" })).toEqual(steer);
	});

	it("keeps a talk's words under another name where the node says nothing", () => {
		const steer = read({
			text: "fix the lock",
			from: "joel",
			now: true,
			id: "t1",
		});
		const judged = steerJudged(steer, { kind: "nothing" });
		expect(judged.text).toBe("fix the lock");
		expect(judged.from).toBe(FROM_UNVOUCHED);
		expect([FROM_UNVOUCHED].filter(isFromPerson)).toEqual([]);
		expect(judged.now).toBeUndefined();
		expect(judged.id).toBe("t1");
		expect(judged.unvouched).toMatch(/node/);
	});

	it("takes no act the node didn't vouch for, and says which", () => {
		const close = steerJudged(read({ act: "close", from: "joel" }), {
			kind: "nothing",
		});
		expect(close.act).toBeUndefined();
		expect(close.text).toMatch(/close this session/);
		const carry = steerJudged(
			read({ act: "carry", to: "kestrel", from: "joel" }),
			{ kind: "nothing" },
		);
		expect(carry.act).toBeUndefined();
		expect(carry.to).toBeUndefined();
		expect(carry.text).toMatch(/carry this session to kestrel/);
		const answer = steerJudged(
			read({ act: "answer", want: "w1", value: "yes", from: "joel" }),
			{ kind: "nothing" },
		);
		expect(answer.act).toBeUndefined();
		expect(answer.want).toBeUndefined();
		expect(answer.given).toBeUndefined();
		expect(answer.text).toMatch(/answer/);
		expect(answer.text).not.toMatch(/yes/);
	});

	it("reads a resume with words as the words alone", () => {
		const judged = steerJudged(
			read({ act: "resume", text: "carry on", from: "joel" }),
			{ kind: "nothing" },
		);
		expect(judged.act).toBeUndefined();
		expect(judged.text).toBe("carry on");
		expect(judged.unvouched).toMatch(/laid no such steer/);
	});

	it("is read by its name where no node answered, which may be an older one", () => {
		const steer = read({ act: "close", from: "joel" });
		expect(steerJudged(steer, { kind: "unreached" })).toEqual(steer);
	});
});

describe("what a node's answer to the word reads as", () => {
	it("is a vouch where it holds what the node laid", () => {
		expect(
			vouchingFrom(
				'{"Ok":{"WasSteered":{"surface":"launcher","at":1797442000000,"typed":true}}}',
			),
		).toEqual(VOUCHED);
		expect(
			vouchingFrom('{"Ok":{"WasSteered":{"surface":"portal","at":5}}}'),
		).toEqual({
			kind: "vouched",
			vouch: { surface: "portal", at: 5, typed: false },
		});
	});

	it("is a vouch with no surface where the node proved his login alone", () => {
		expect(
			vouchingFrom(
				'{"Ok":{"WasSteered":{"surface":null,"at":5,"typed":true}}}',
			),
		).toEqual({ kind: "vouched", vouch: { at: 5, typed: true } });
	});

	it("is nothing where the node knows the word and holds no mark", () => {
		expect(vouchingFrom('{"Ok":{"WasSteered":null}}')).toEqual({
			kind: "nothing",
		});
	});

	it("is an older node where the word itself is refused as unknown", () => {
		expect(
			vouchingFrom(
				'{"Err":"not a request: unknown variant `WasSteered`, expected one of `Machine`"}',
			),
		).toEqual({ kind: "older" });
		expect(
			vouchingFrom(
				'{"Err":"not an ask of the worker socket: unknown variant `WasSteered`, expected `Leases`"}',
			),
		).toEqual({ kind: "older" });
	});

	it("is nothing for any other refusal, or a line that is no answer", () => {
		for (const line of [
			'{"Err":"not a request: invalid type: integer `1`, expected a string"}',
			'{"Err":"this steer is another address\'s"}',
			// A refusal that says back a name its writer chose.
			'{"Err":"not an ask of the worker socket: invalid value: string \\"1-unknown variant.json\\", expected a steer\'s name"}',
			'{"Ok":{"WasSteered":{"surface":7,"at":5}}}',
			'{"Ok":{"WasSteered":{"surface":"launcher"}}}',
			'{"Err":"process 7 isn\'t the pi this node proves goes by AB12CD, so it is told nothing of a steer sent there: ask from that session\'s own pi"}',
			'{"Ok":"Sessions"}',
			"not json",
		]) {
			expect(vouchingFrom(line)).toEqual({ kind: "nothing" });
		}
	});
});

describe("a steer's sha", () => {
	it("is the sha256 of the file's bytes, in hex", () => {
		expect(steerSha("abc")).toBe(
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
		);
	});
});

describe("taking an inbox on the node's word", () => {
	let root: string;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "steer-vouch-"));
	});

	/** Written as the node writes: a temporary name, renamed in. */
	function put(inbox: string, name: string, body: object): string {
		const raw = JSON.stringify(body);
		writeFileSync(join(inbox, `${name}.tmp`), raw);
		renameSync(join(inbox, `${name}.tmp`), join(inbox, name));
		return raw;
	}

	it("asks once for each steer that claims him, by address, name and sha", async () => {
		const inbox = inboxOf(root, "ab12cd");
		await takenSteers(inbox, "1");
		const talk = put(inbox, "1-a.json", { text: "fix the lock", from: "joel" });
		put(inbox, "2-b.json", { act: "stop", from: "joel" });
		put(inbox, "3-c.json", { act: "close", from: "joel" });
		const asked: AskedOfNode[] = [];
		const taken = await takenSteers(
			inbox,
			"1",
			undefined,
			undefined,
			undefined,
			async (one) => {
				asked.push(one);
				return one.name === "1-a.json" ? VOUCHED : { kind: "nothing" };
			},
		);
		expect(asked.map((one) => one.name)).toEqual(["1-a.json", "3-c.json"]);
		expect(asked[0]).toEqual({
			address: "AB12CD",
			name: "1-a.json",
			sha: steerSha(talk),
		});
		const [his, stop, close] = taken.steers;
		expect(his?.from).toBe("joel");
		expect(his?.asked?.surface).toBe("launcher");
		expect(stop?.act).toBe("stop");
		expect(close?.act).toBeUndefined();
		expect(close?.from).toBe(FROM_UNVOUCHED);
		expect(readdirSync(inbox)).toEqual([]);
	});

	it("takes no move to plain pi the node didn't lay, where its taker says the session has no screen of pi's", async () => {
		const inbox = inboxOf(root, "AB12CD");
		await takenSteers(inbox, "1");
		put(inbox, "1-a.json", { act: "move", to: "pi", from: "joel" });
		put(inbox, "2-b.json", { act: "move", to: "pi", from: "joel" });
		const asked: string[] = [];
		const taken = await takenSteers(
			inbox,
			"1",
			undefined,
			undefined,
			undefined,
			async (one) => {
				asked.push(one.name);
				return one.name === "1-a.json" ? VOUCHED : { kind: "nothing" };
			},
			(steer) => asksVouch(steer, true),
		);

		expect(asked).toEqual(["1-a.json", "2-b.json"]);
		const [his, unlaid] = taken.steers;
		expect(his).toMatchObject({ act: "move", to: "pi", from: "joel" });
		expect(his?.asked?.surface).toBe("launcher");
		expect(unlaid?.act, "its act is not taken").toBeUndefined();
		expect(unlaid?.from).toBe(FROM_UNVOUCHED);
		expect(unlaid?.text).toBe(
			"A steer asking to move this session lay in its steer inbox under the person's name. It was not taken.",
		);
	});

	it("reads an asker that fails as no node answering, by the steer's name", async () => {
		const inbox = inboxOf(root, "AB12CD");
		await takenSteers(inbox, "1");
		put(inbox, "1-a.json", { text: "fix the lock", from: "joel" });
		const taken = await takenSteers(
			inbox,
			"1",
			undefined,
			undefined,
			undefined,
			() => Promise.reject(new Error("no socket")),
		);
		expect(taken.steers[0]?.from).toBe("joel");
		expect(taken.steers[0]?.text).toBe("fix the lock");
		expect(readdirSync(inbox)).toEqual([]);
	});

	it("reads every steer by its name where nothing asks the node", async () => {
		const inbox = inboxOf(root, "AB12CD");
		await takenSteers(inbox, "1");
		put(inbox, "1-a.json", { act: "close", from: "joel" });
		const taken = await takenSteers(inbox, "1");
		expect(taken.steers[0]?.act).toBe("close");
		expect(taken.steers[0]?.from).toBe("joel");
	});
});
