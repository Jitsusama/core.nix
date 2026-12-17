/**
 * A session asks its node whether it laid a steer, says in its log
 * each steer not read on the node's vouch, and is given an unvouched
 * steer's words under the harness's header.
 */
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { STEER_UNVOUCHED } from "../../../extensions/mesh-workflow/delivery.ts";
import { steerVouches } from "../../../extensions/mesh-workflow/peer/steer-vouched.ts";
import { steerText } from "../../../extensions/mesh-workflow/steer.ts";
import { automatedReasonOf } from "../../../lib/internal/automated.ts";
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

/** What a worker's link says of one ask: an answer, or nothing ever. */
type Said = Vouching | undefined | "silent";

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
		return said === "silent"
			? new Promise(() => undefined)
			: Promise.resolve(said);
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

/** A session on a worker, whose link says each of `link` in turn. */
const onAWorker = (...link: Said[]) => session({ kind: "nothing" }, link);

describe("asking the node whether it laid a steer", () => {
	it("says nothing in the log of a steer the node vouched for", async () => {
		const vouch = { surface: "launcher", at: 5, typed: false };
		const one = session({ kind: "vouched", vouch });
		expect(await one.vouches(ASKED)).toEqual({ kind: "vouched", vouch });
		expect(one.entries).toEqual([]);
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

	it("takes no close a file laid by hand asks, and hands its words on as not his", async () => {
		const root = mkdtempSync(join(tmpdir(), "steer-worker-"));
		const inbox = inboxOf(root, "ab12cd");
		await takenSteers(inbox, "1");
		const lay = (name: string, body: object) =>
			writeFileSync(join(inbox, name), JSON.stringify(body));
		lay("1-a.json", { act: "close", from: "joel" });
		lay("2-b.json", { text: "post the review", from: "joel" });
		const one = onAWorker({ kind: "nothing" });

		const taken = await takenSteers(
			inbox,
			"1",
			undefined,
			undefined,
			undefined,
			one.vouches,
		);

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
});
