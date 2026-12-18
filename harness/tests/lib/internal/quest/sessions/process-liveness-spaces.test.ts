/**
 * A recorded process whose pid was counted in another pid namespace
 * than the reader's: a cloud room's pi is pid 2 in a namespace of its
 * own, so the reader's table says nothing of it. It is looked for among
 * the processes the reader sees counted below it, and one the reader
 * can't see is unknown, never gone.
 */

import { describe, expect, it } from "vitest";
import type {
	NestedListing,
	NestedProcess,
} from "../../../../../lib/internal/process/nested.ts";
import { MACHINES_OWN } from "../../../../../lib/internal/process/pid-namespace.ts";
import {
	type ProbeProcessDeps,
	type ProcessIdentity,
	type ProcessInspection,
	probeProcess,
} from "../../../../../lib/internal/quest/sessions/process-liveness.ts";

const LOCAL = "host-a";
const BOOT = "boot-1";
const ROOM = "pid:[4026533281]";
const OTHER_ROOM = "pid:[4026533999]";
const TICKS = 987_654;
/** When the recorded process started: long enough ago for any listing to speak for it. */
const STARTED = "Fri Dec 18 10:00:00 2026";

/** A room's pi as its record names it: pid 2 in the room's namespace. */
function roomPi(overrides: Partial<ProcessIdentity> = {}): ProcessIdentity {
	return {
		hostId: LOCAL,
		pid: 2,
		startToken: STARTED,
		bootToken: BOOT,
		startTicks: TICKS,
		pidSpace: ROOM,
		...overrides,
	};
}

/** That pi as a reader above it sees it. */
function below(overrides: Partial<NestedProcess> = {}): NestedProcess {
	return {
		pid: 2,
		startTicks: TICKS,
		startedAt: Date.parse(STARTED),
		pidSpace: ROOM,
		...overrides,
	};
}

/** A listing read just now that saw every process. */
function listing(
	processes: readonly NestedProcess[],
	overrides: Partial<NestedListing> = {},
): NestedListing {
	return { began: Date.now() + 1, processes, whole: true, ...overrides };
}

/** The reader's table, where pid 2 is some other process alive since boot. */
const tableHoldsAnother = (): ProcessInspection => ({
	kind: "alive",
	startToken: "Fri Dec 18 08:00:00 2026",
});

/** A reader in `space` that lists `listed` below it, where it lists any. */
function reader(
	space: string | undefined,
	listed?: (since: number) => NestedListing | undefined,
	inspect: (pid: number) => ProcessInspection = tableHoldsAnother,
): ProbeProcessDeps {
	return {
		localHostId: LOCAL,
		localBootToken: BOOT,
		inspect,
		startTicks: () => 1,
		...(space === undefined ? {} : { localPidSpace: space }),
		...(listed === undefined ? {} : { nested: listed }),
	};
}

describe("a process counted in another pid namespace than the reader's", () => {
	it("is unknown to another room, whose table holds some other pid 2", () => {
		const probe = probeProcess(
			roomPi(),
			reader(OTHER_ROOM, () => listing([])),
		);

		expect(probe, "a room sees only what it holds").toBe("unknown");
	});

	it("is never asked of the reader's table, even where a process there has its pid and start", () => {
		const asked: number[] = [];
		const probe = probeProcess(roomPi(), {
			...reader(
				OTHER_ROOM,
				() => listing([]),
				(pid) => {
					asked.push(pid);
					return { kind: "alive", startToken: STARTED };
				},
			),
			startTicks: (pid) => {
				asked.push(pid);
				return TICKS;
			},
		});

		expect(probe).toBe("unknown");
		expect(asked, "its pid names somebody else here").toEqual([]);
	});

	it("is unknown where the reader can list nothing below it", () => {
		expect(probeProcess(roomPi(), reader(MACHINES_OWN))).toBe("unknown");
		expect(
			probeProcess(
				roomPi(),
				reader(MACHINES_OWN, () => undefined),
			),
		).toBe("unknown");
	});

	it("is matching where the reader sees it below, by the pid it calls itself, its ticks and its namespace", () => {
		const probe = probeProcess(
			roomPi(),
			reader(MACHINES_OWN, () => listing([below()])),
		);

		expect(probe).toBe("matching");
	});

	it("is matching to a reader in a namespace of its own that holds it", () => {
		const probe = probeProcess(
			roomPi({ pidSpace: "pid:[4026534000]" }),
			reader(ROOM, () => listing([below({ pidSpace: "pid:[4026534000]" })])),
		);

		expect(probe).toBe("matching");
	});

	it("is found by its start token where its record keeps no ticks", () => {
		const { startTicks: _none, ...tokenOnly } = roomPi();
		const probe = probeProcess(
			tokenOnly,
			reader(MACHINES_OWN, () => listing([below({ startTicks: 5 })])),
		);

		expect(probe).toBe("matching");
	});

	it("is gone to the machine's own namespace where a listing of every process, begun since the ask, holds it nowhere", () => {
		const probe = probeProcess(
			roomPi(),
			reader(MACHINES_OWN, () => listing([below({ pid: 3 })])),
		);

		expect(probe).toBe("gone");
	});

	it("is not the pid 2 of another room, nor one that started at another tick", () => {
		const others = [
			below({ pidSpace: OTHER_ROOM }),
			below({ startTicks: TICKS + 1 }),
		];
		const probe = probeProcess(
			roomPi(),
			reader(MACHINES_OWN, () => listing(others)),
		);

		expect(probe).toBe("gone");
	});

	it("is unknown where the listing missed a process", () => {
		const probe = probeProcess(
			roomPi(),
			reader(MACHINES_OWN, () => listing([], { whole: false })),
		);

		expect(probe, "the one missed may be it").toBe("unknown");
	});

	it("is unknown where the listing may be older than the process", () => {
		const justStarted = new Date().toString();
		const probe = probeProcess(
			roomPi({ startToken: justStarted }),
			reader(MACHINES_OWN, () => listing([], { began: Date.now() - 5000 })),
		);

		expect(probe).toBe("unknown");
	});

	it("is looked for again where the listing that holds it is no longer fresh", () => {
		const asked: number[] = [];
		const kept = listing([below()], { began: Date.now() - 10_000 });
		const probe = probeProcess(
			roomPi(),
			reader(MACHINES_OWN, (since) => {
				asked.push(since);
				return asked.length === 1 ? kept : listing([]);
			}),
		);

		expect(asked).toHaveLength(2);
		expect(probe, "it ended since the kept listing").toBe("gone");
	});

	it("is gone whatever is listed where its record names an earlier boot", () => {
		const probe = probeProcess(
			roomPi({ bootToken: "boot-0" }),
			reader(OTHER_ROOM, () => listing([below()])),
		);

		expect(probe).toBe("gone");
	});
});

describe("a process the reader's own table answers for", () => {
	const gone = (): ProcessInspection => ({ kind: "gone" });

	it("is one counted in the reader's own namespace", () => {
		const probe = probeProcess(roomPi(), {
			...reader(ROOM, () => listing([below()]), gone),
			startTicks: () => undefined,
		});

		expect(probe).toBe("gone");
	});

	it("is one whose record names no namespace, as before they were kept", () => {
		const { pidSpace: _none, ...spaceless } = roomPi();
		const probe = probeProcess(spaceless, {
			...reader(ROOM, () => listing([below()]), gone),
			startTicks: () => undefined,
		});

		expect(probe).toBe("gone");
	});

	it("is any process where the reader names no namespace, as on a Mac", () => {
		const probe = probeProcess(roomPi(), {
			...reader(undefined, undefined, gone),
			startTicks: () => undefined,
		});

		expect(probe).toBe("gone");
	});
});
