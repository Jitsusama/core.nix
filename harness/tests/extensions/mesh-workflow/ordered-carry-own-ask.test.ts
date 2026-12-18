/**
 * What becomes of the background command that asked a session's own
 * carry, once that carry goes: the close stops it, so its end is left
 * for the session's start where it lands, in words of its own, and no
 * note names it as a wait to start again, which would have it ask
 * again.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import type { OrderedCarryHost } from "../../../extensions/mesh-workflow/ordered-carry.ts";
import {
	namedStopped,
	stoppedEnds,
	waitsAmong,
	worksAmong,
} from "../../../extensions/mesh-workflow/peer/carry-stops.ts";
import { carryJobs } from "../../../extensions/mesh-workflow/peer/carry-tells.ts";
import { announceJobHost, type RunningJob } from "../../../lib/jobs/host.ts";
import type { LeftEnd } from "../../../lib/jobs/leaving.ts";
import { ORDER, session } from "./support/ordering.ts";

/** The asking as the job list names it, cut at sixty characters. */
const ASKING = "sleep 75; mycelium carry QEST-20261218-KM50BQ --to skiff ...";

/** A session whose host keeps what it is asked to leave. */
function leaving(over: Partial<OrderedCarryHost> = {}) {
	const left: (readonly LeftEnd[])[] = [];
	const one = session({
		leave: (ends) => {
			one.did.push("leave");
			left.push(ends);
			return () => one.did.push("take back");
		},
		...over,
	});
	return { ...one, left };
}

describe("the command that asked a session's own carry, once the carry goes", () => {
	it("has its end left under its own id, saying it asked and what is left to ask", async () => {
		const one = leaving({
			stopping: () => [{ id: "j3", label: ASKING, asks: true }],
		});

		await one.ordering.order(ORDER);

		expect(one.left).toEqual([
			[
				{
					jobId: "j3",
					label: ASKING,
					text: `The carry to skiff stopped \`${ASKING}\`, a background command that only waited and asked this session's own carry: it did not come with the session and ended with no result. Ask again here only where it would have asked for another carry than the one that brought the session here.`,
				},
			],
		]);
	});

	it("is named in no note as a wait to start again", async () => {
		const one = leaving({
			stopping: () => [{ id: "j3", label: ASKING, asks: true }],
		});

		await one.ordering.order(ORDER);

		expect(one.noted).toEqual([]);
		expect(one.did.slice(0, 2)).toEqual(["leave", "carry to skiff"]);
	});

	it("is left out of the note that names a wait stopped beside it", async () => {
		const one = leaving({
			stopping: () => [
				{ id: "j3", label: ASKING, asks: true },
				{ id: "j4", label: "sleep 600", waits: true },
			],
		});

		await one.ordering.order(ORDER);

		expect(one.noted).toHaveLength(1);
		expect(one.noted[0]).toContain(
			"stopped a background command that only waited, as the session closed here:\n- sleep 600\nThe session",
		);
		expect(one.left[0]?.map((end) => end.jobId)).toEqual(["j3", "j4"]);
		expect(one.left[0]?.[1]?.text).toContain(
			"a background command that only waited: it did not come",
		);
	});
});

describe("the person's own Carry, of a session whose command would ask one", () => {
	it("leaves that command's end as an asking's, not as work's", () => {
		const running = [
			{ id: "j3", label: ASKING, asks: true },
			{ id: "j4", label: "./deploy.sh staging" },
		];

		const waits = waitsAmong(running);
		const works = worksAmong(running);

		expect(waits.map((job) => job.id)).toEqual(["j3"]);
		expect(works.map((job) => job.id)).toEqual(["j4"]);
		const ends = stoppedEnds(waits, "skiff", works);
		expect(ends[0]?.text).toContain(
			"that only waited and asked this session's own carry",
		);
		expect(ends[1]?.text).toContain("a background command still at work");
		expect(namedStopped([...waits, ...works], running, true)).toEqual([
			"./deploy.sh staging",
		]);
	});
});

describe("what a carry is told of the jobs that ask the session's own carry", () => {
	/** What a carry is told of `running`, the call of j3 judged an asking. */
	function told(running: RunningJob[]) {
		const bus = createEventBus();
		const dispose = announceJobHost(bus, {
			start: () => {
				throw new Error("no job is started here");
			},
			running: () => running,
		});
		try {
			return carryJobs(
				bus,
				new Map(),
				() => "s1",
				new Map([["call-3", "background j3: sleep 75; mycelium carry"]]),
			).stopping();
		} finally {
			dispose();
		}
	}

	it("is that its command asks, and nothing of a fleet under the same id", () => {
		expect(told([{ id: "j3", kind: "shell", label: ASKING }])).toEqual([
			{ id: "j3", label: ASKING, waits: undefined, asks: true },
		]);
		expect(told([{ id: "j3", kind: "subagent", label: ASKING }])).toEqual([
			{ id: "j3", label: ASKING, waits: false },
		]);
	});

	it("is nothing of any other command", () => {
		expect(
			told([{ id: "j4", kind: "shell", label: "./deploy.sh staging" }]),
		).toEqual([{ id: "j4", label: "./deploy.sh staging", waits: undefined }]);
	});
});
