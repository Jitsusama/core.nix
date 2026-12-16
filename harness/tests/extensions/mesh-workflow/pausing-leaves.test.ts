/**
 * What a person's Carry leaves of the session's background jobs: the
 * end of each wait its close stops, asked of the jobs' keeper before
 * the log is copied, so the session's start where it lands says each
 * in a turn of its own (lib/jobs/leaving.ts), and taken back where the
 * carry doesn't go.
 */
import { describe, expect, it } from "vitest";
import type { LeftEnd } from "../../../lib/jobs/leaving.ts";
import { session } from "./support/pausing.ts";

/** A keeper that writes what it is asked, counting each time it is taken back. */
function keeper() {
	const asked: (readonly LeftEnd[])[] = [];
	const back: number[] = [];
	return {
		asked,
		/** The asks whose record was taken back, by their order. */
		back,
		leave: (ends: readonly LeftEnd[]) => {
			const which = asked.push(ends);
			return () => {
				back.push(which);
			};
		},
	};
}

const WAIT = { id: "j7", label: "sleep 600", waits: true };
const BUILD = { id: "j8", label: "pnpm test", waits: false };

describe("the waits a person's Carry stops as the session closes", () => {
	it("are left in its log by the jobs' keeper, each under its job, before its work is carried", async () => {
		const keeps = keeper();
		const one = session(true, async () => {}, {
			stopping: () => [WAIT, BUILD],
			leave: keeps.leave,
		});

		await one.pausing.carry("skiff");

		expect(one.did).toEqual(["leave", "carry to skiff", "close"]);
		expect(keeps.asked).toEqual([
			[
				{
					jobId: "j7",
					label: "sleep 600",
					text: expect.stringContaining(
						"The carry to skiff stopped `sleep 600`, a background command that only waited",
					),
				},
			],
		]);
		expect(keeps.back, "nothing is taken back of a carry that went").toEqual(
			[],
		);
	});

	// A result that had finished and was not yet said is left by the
	// same ask, so it is asked with no wait to name.
	it("are asked of the keeper with none to name too, for a result not yet said", async () => {
		const keeps = keeper();
		const one = session(true, async () => {}, {
			stopping: () => [BUILD],
			leave: keeps.leave,
		});

		await one.pausing.carry("skiff");

		expect(keeps.asked).toEqual([[]]);
	});

	it("are asked of nobody where a session's host names no jobs' keeper", async () => {
		const one = session(true);

		await one.pausing.carry("skiff");

		expect(one.did).toEqual(["carry to skiff", "close"]);
	});

	it("are taken back where its work couldn't be carried, and it stays open", async () => {
		const keeps = keeper();
		const one = session(
			true,
			async () => {
				throw new Error("the scratch folder can't be written");
			},
			{ stopping: () => [WAIT], leave: keeps.leave },
		);

		await one.pausing.carry("skiff");

		expect(keeps.back, "the one record, once").toEqual([1]);
		expect(one.did, "it never closes").toEqual(["leave", "carry to skiff"]);
		expect(one.told.at(-1)).toContain("the scratch folder can't be written");
	});

	it("are taken back where its node says the carry never left", async () => {
		const keeps = keeper();
		const one = session(true, async () => {}, {
			stopping: () => [WAIT],
			leave: keeps.leave,
			// Its close never lands, so it is here to be told.
			afterwards: () => {},
		});
		await one.pausing.carry("skiff");

		one.pausing.neverLeft();
		one.pausing.neverLeft();

		expect(keeps.back, "the one record, once").toEqual([1]);
	});

	// A Carry under way looks at the mark of the one before it, which is
	// the one that never left: what this one left goes with its copy.
	it("are kept of a Carry under way that finds the one before it never left", async () => {
		const keeps = keeper();
		let again = false;
		const one = session(
			true,
			async () => {
				if (again) one.pausing.neverLeft();
			},
			{
				stopping: () => [WAIT],
				leave: keeps.leave,
				afterwards: () => {},
			},
		);
		await one.pausing.carry("skiff");
		again = true;

		await one.pausing.carry("skiff");

		expect(keeps.asked, "each carry asks").toHaveLength(2);
		expect(keeps.back, "the first carry's record alone").toEqual([1]);
	});

	it("keep it open, saying why, where the keeper can't leave them", async () => {
		const one = session(true, async () => {}, {
			stopping: () => [WAIT],
			leave: () => {
				throw new Error("the log can't be written");
			},
		});

		await one.pausing.carry("skiff");

		expect(one.did, "nothing is carried or closed").toEqual(["leave"]);
		expect(one.told.at(-1)).toBe(
			"This session's work couldn't be carried to skiff, so it stays open: the log can't be written",
		);
		one.pausing.started();
		expect(one.did, "and a run that starts goes on").toEqual(["leave"]);
	});

	it.each([
		[
			"the code it runs keeps it from carrying",
			{ behind: () => "its install left this harness" },
		],
		[
			"the machine wouldn't take what it holds",
			{ untakenBy: async () => "it holds ~/src/app, which no room takes" },
		],
	])("are asked of nobody where %s", async (_why, refusing) => {
		const keeps = keeper();
		const one = session(false, async () => {}, {
			stopping: () => [WAIT],
			leave: keeps.leave,
			...refusing,
		});

		await one.pausing.carry("skiff");

		expect(keeps.asked, "its run goes on, its waits with it").toEqual([]);
		expect(one.did).toEqual([]);
	});
});
