/**
 * A session asks its node whether it laid a steer, says in its log
 * each steer not read on the node's vouch, and is given an unvouched
 * steer's words under the harness's header.
 */
import { describe, expect, it } from "vitest";
import { STEER_UNVOUCHED } from "../../../extensions/mesh-workflow/delivery.ts";
import { steerVouches } from "../../../extensions/mesh-workflow/peer/steer-vouched.ts";
import { steerText } from "../../../extensions/mesh-workflow/steer.ts";
import { automatedReasonOf } from "../../../lib/internal/automated.ts";
import { steerFrom } from "../../../lib/mesh/steer.ts";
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

/** A session whose node answers `answer`, and the entries its log takes. */
function session(answer: Vouching, workerLink?: object) {
	const entries: Entry[] = [];
	const sockets: (string | undefined)[] = [];
	const vouches = steerVouches(
		{
			env: { XDG_RUNTIME_DIR: "/run/user/1000", MYCELIUM_REALM: "tern" },
			pi: {
				appendEntry: (type: string, data?: unknown) => {
					const said = typeof data === "object" && data !== null ? data : {};
					entries.push({ type, ...said });
				},
			},
			workerLink,
		},
		async (socket) => {
			sockets.push(socket);
			return answer;
		},
	);
	return { entries, sockets, vouches };
}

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

	it("asks a worker's node nothing, and reads its steers by name", async () => {
		const one = session({ kind: "nothing" }, {});
		expect(await one.vouches(ASKED)).toEqual({ kind: "older" });
		expect(one.sockets).toEqual([]);
		expect(one.entries[0]?.read).toBe("by-name");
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
