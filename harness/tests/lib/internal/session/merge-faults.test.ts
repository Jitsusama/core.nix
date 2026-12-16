/**
 * A merge that failed in the tool, as it is said on the bus for the
 * shell's rule to hear, and the road taken as it is said back.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import type { FaultedMerge } from "../../../../lib/core/github-cli/index.ts";
import {
	onFaultRoadTaken,
	onMergeFaulted,
	sayFaultRoadTaken,
	sayMergeFaulted,
} from "../../../../lib/internal/session/merge-faults.ts";

const FAULT: FaultedMerge = {
	owner: "acme",
	repo: "widgets",
	number: 7,
	head: "b8210c7420448a5390ca3b2d8bc65c5ceab2af0f",
};

describe("a merge that failed in the tool", () => {
	it("is heard as it was said", () => {
		const bus = createEventBus();
		const heard: FaultedMerge[] = [];
		onMergeFaulted(bus, (fault) => heard.push(fault));

		expect(sayMergeFaulted(bus, FAULT), "said").toBe(true);

		expect(heard).toEqual([FAULT]);
	});

	// The shell's merge is held to the head the tool's was, so a fault
	// that names none whole opens nothing.
	it.each([
		["a head cut short", { ...FAULT, head: FAULT.head.slice(0, 12) }],
		["no head", { ...FAULT, head: "" }],
		["no repository", { ...FAULT, repo: "" }],
		["no pull request", { ...FAULT, number: 0 }],
	])("is not said with %s", (_, fault) => {
		const bus = createEventBus();
		const heard: FaultedMerge[] = [];
		onMergeFaulted(bus, (one) => heard.push(one));

		expect(sayMergeFaulted(bus, fault), "said").toBe(false);

		expect(heard).toEqual([]);
	});

	it("is not heard from a payload that is none", () => {
		const bus = createEventBus();
		const heard: FaultedMerge[] = [];
		onMergeFaulted(bus, (fault) => heard.push(fault));
		onFaultRoadTaken(bus, (fault) => heard.push(fault));

		bus.emit("session:merge-faulted:v1", { ...FAULT, number: "7" });
		bus.emit("session:fault-road-taken:v1", "acme/widgets#7");

		expect(heard).toEqual([]);
	});
});

describe("a faulted merge the shell let through", () => {
	it("is heard as it was said, and by no listener for a fault", () => {
		const bus = createEventBus();
		const taken: FaultedMerge[] = [];
		const faulted: FaultedMerge[] = [];
		onFaultRoadTaken(bus, (fault) => taken.push(fault));
		onMergeFaulted(bus, (fault) => faulted.push(fault));

		sayFaultRoadTaken(bus, FAULT);

		expect(taken).toEqual([FAULT]);
		expect(faulted).toEqual([]);
	});
});
