/**
 * What pauses a shedding at a piece's end on the machine it runs on:
 * the kernel's reclaim having given up or the apps' memory stalling
 * more than a tenth of a second in a minute; and what it rests for, the
 * apps waiting on the disk past twice what they did before the run,
 * weighed over the run's own last ten seconds.
 */

import { describe, expect, it } from "vitest";
import {
	homeStops,
	type StopReads,
} from "../../../extensions/spend-workflow/shed-stops.ts";

/** A pressure file's text, as the kernel writes one. */
function pressure(avg10: number, avg300: number, total: number): string {
	return [
		`some avg10=${avg10.toFixed(2)} avg60=0.00 avg300=${avg300.toFixed(2)} total=${total}`,
		"full avg10=0.00 avg60=0.00 avg300=0.00 total=0",
		"",
	].join("\n");
}

/** Reads that change as a test moves them, and the clock beside them. */
function machine(start: Partial<Record<keyof StopReads, string>> = {}) {
	const state: {
		now: number;
		zoneinfo?: string;
		appsMemory?: string;
		appsIo?: string;
	} = { now: 0, ...start };
	const reads: StopReads = {
		zoneinfo: () => state.zoneinfo,
		appsMemory: () => state.appsMemory,
		appsIo: () => state.appsIo,
	};
	return { state, stops: homeStops(reads, () => state.now) };
}

describe("what pauses a shedding", () => {
	it("is nothing on a machine that keeps none of the three reads", () => {
		const { stops } = machine();

		expect(stops.pause()).toBeUndefined();
		expect(stops.reads()).toEqual({});
	});

	it("is nothing while the machine reads quiet", () => {
		const { state, stops } = machine({
			zoneinfo: "Node 0, zone Normal\n  node_unreclaimable:  0\n",
			appsMemory: pressure(0, 0, 1000),
			appsIo: pressure(0.2, 0.3, 5000),
		});
		state.now = 30_000;
		state.appsMemory = pressure(0, 0, 60_000);

		expect(stops.pause()).toBeUndefined();
		expect(stops.waits()).toBeUndefined();
		expect(stops.reads()).toEqual({
			reclaimGaveUp: false,
			appsStallUs: 59_000,
			appsDiskWait: [0.3, 0],
		});
	});

	it("is the kernel's reclaim having given up on a node", () => {
		const { stops } = machine({
			zoneinfo:
				"Node 0, zone DMA\n  node_unreclaimable:  0\nNode 1, zone Normal\n  node_unreclaimable:  1\n",
		});

		expect(stops.pause()).toBe("The kernel's reclaim gave up on a node.");
	});

	it("is the apps' memory stalling more than 100,000 us in a minute", () => {
		const { state, stops } = machine({ appsMemory: pressure(0, 0, 1000) });
		state.now = 20_000;
		state.appsMemory = pressure(0, 0, 151_000);

		expect(stops.pause()).toBe(
			"The apps' memory stalled 150000 us in a minute.",
		);
	});

	it("counts a stall only over the minute before, not the whole run", () => {
		const { state, stops } = machine({ appsMemory: pressure(0, 0, 0) });
		state.now = 30_000;
		state.appsMemory = pressure(0, 0, 90_000);
		expect(stops.pause()).toBeUndefined();

		state.now = 100_000;
		state.appsMemory = pressure(0, 0, 150_000);

		expect(stops.pause()).toBeUndefined();
	});

	it("rests, and ends nothing, while the apps wait on the disk past twice what they did before the run", () => {
		const { state, stops } = machine({ appsIo: pressure(0, 2, 0) });
		state.now = 5000;
		state.appsIo = pressure(0, 2, 150_000);
		expect(stops.waits()).toBeUndefined();

		state.now = 10_000;
		state.appsIo = pressure(0, 2.1, 450_000);

		expect(stops.waits()).toBe(
			"The apps' disk wait reads 4.5%, past twice the 2% before the run.",
		);
		expect(stops.pause()).toBeUndefined();
		expect(stops.reads()).toMatchObject({ appsDiskWait: [2, 4.5] });
	});

	it("takes a quiet disk's wait before the run as one percent, and weighs the last ten seconds alone", () => {
		const { state, stops } = machine({ appsIo: pressure(0, 0, 0) });
		state.now = 10_000;
		state.appsIo = pressure(0, 0, 150_000);
		expect(stops.waits()).toBeUndefined();

		state.now = 20_000;
		state.appsIo = pressure(0, 0, 400_000);

		expect(stops.waits()).toBe(
			"The apps' disk wait reads 2.5%, past twice the 1% before the run.",
		);
	});

	it("starts its weighing anew where the kernel's total falls", () => {
		const { state, stops } = machine({ appsIo: pressure(0, 0, 5_000_000) });
		state.now = 5000;
		state.appsIo = pressure(0, 0, 0);
		expect(stops.waits()).toBeUndefined();
		expect(stops.reads()).toMatchObject({ appsDiskWait: [0, 0] });

		state.now = 10_000;
		state.appsIo = pressure(0, 0, 150_000);

		expect(stops.waits()).toBe(
			"The apps' disk wait reads 3%, past twice the 1% before the run.",
		);
	});

	it("weighs nothing of a run with less than a second behind it", () => {
		const { state, stops } = machine({ appsIo: pressure(0, 0, 0) });

		state.now = 500;
		state.appsIo = pressure(0, 0, 400_000);

		expect(stops.waits()).toBeUndefined();
		expect(stops.reads()).toMatchObject({ appsDiskWait: [0, 0] });
	});

	it("leaves out what the apps waited before the run began, whatever the kernel still averages of it", () => {
		const { state, stops } = machine({ appsIo: pressure(9, 0, 1_000_000) });

		state.now = 5000;

		expect(stops.waits()).toBeUndefined();
		expect(stops.reads()).toMatchObject({ appsDiskWait: [0, 0] });
	});

	it("says the apps' memory stall since it began, for a shrink to be weighed by", () => {
		const { state, stops } = machine({ appsMemory: pressure(0, 0, 500) });
		state.appsMemory = pressure(0, 0, 12_500);

		expect(stops.stallUs()).toBe(12_000);
	});
});
