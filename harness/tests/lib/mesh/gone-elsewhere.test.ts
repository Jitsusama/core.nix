import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	GONE_FOR_MS,
	goneAsLastSaid,
	goneElsewhere,
	goneSince,
	nodeClaims,
	wentAfter,
} from "../../../lib/mesh/gone-elsewhere.ts";

let claims: string;

beforeEach(() => {
	claims = mkdtempSync(join(tmpdir(), "gone-elsewhere-"));
});

afterEach(() => {
	rmSync(claims, { recursive: true, force: true });
});

/** A linked machine's gone sessions, as the node writes them. */
function goneOn(link: string, sessions: Record<string, unknown>) {
	writeFileSync(join(claims, `${link}.gone`), JSON.stringify(sessions));
}

describe("goneAsLastSaid", () => {
	it("says what the session's last presence said beside where it lived", () => {
		goneOn("room-a", {
			s1: {
				at: 100,
				presence: {
					addresses: ["OISYM9", "84FECD08"],
					machine: "room-a",
					ended: "2026-12-17T09:40:00.000Z",
					unreachableSince: 90,
					startedByAs: "XP2B6K",
				},
			},
		});

		expect(goneAsLastSaid("OISYM9", claims)).toEqual({
			machine: "room-a",
			at: 100,
			last: {
				session: "s1",
				addresses: ["OISYM9", "84FECD08"],
				ended: "2026-12-17T09:40:00.000Z",
				unreachableSince: 90,
				startedBy: "XP2B6K",
			},
		});
	});

	it("leaves out an end no clock reads, a mark that is no number and a starter that is no cell", () => {
		goneOn("room-a", {
			s1: {
				at: 100,
				presence: {
					addresses: ["OISYM9"],
					ended: "soon",
					unreachableSince: "90",
					startedByAs: "person",
				},
			},
		});

		expect(goneAsLastSaid("OISYM9", claims)?.last).toEqual({
			session: "s1",
			addresses: ["OISYM9"],
		});
		expect(goneAsLastSaid("NOPE00", claims)).toBeUndefined();
	});
});

describe("goneElsewhere", () => {
	it("names where the latest session that went by an address lived", () => {
		goneOn("room-a", {
			s1: {
				at: 100,
				presence: { addresses: ["OISYM9", "84FECD08"], machine: "room-a" },
			},
		});
		// The newer entry is in the file that sorts later, so taking the
		// first found would name room-a.
		goneOn("zephyr", {
			s2: {
				at: 200,
				presence: {
					addresses: ["OISYM9"],
					machine: "kestrel",
					relayedFrom: "room-b",
				},
			},
		});

		expect(goneElsewhere("OISYM9", claims)).toEqual({
			machine: "room-b",
			at: 200,
		});
		expect(goneElsewhere("84FECD08", claims)).toEqual({
			machine: "room-a",
			at: 100,
		});
	});

	it("knows none an address no gone session went by", () => {
		goneOn("room-a", {
			s1: { at: 100, presence: { addresses: ["OISYM9"] } },
		});

		expect(goneElsewhere("HBZALA", claims)).toBeUndefined();
	});

	it("takes the linked machine's name when the presence names none", () => {
		goneOn("room-a", {
			s1: { at: 100, presence: { addresses: ["OISYM9"] } },
		});

		expect(goneElsewhere("OISYM9", claims)?.machine).toBe("room-a");
	});

	it("passes over a file caught mid-write, an entry of another shape and other claims, to one beside them", () => {
		writeFileSync(join(claims, "room-a.gone"), '{"s1": {"at": 1');
		goneOn("room-b", {
			s1: { at: "soon", presence: { addresses: ["OISYM9"] } },
			s2: { at: 5, presence: { addresses: "OISYM9" } },
			s3: { at: 6 },
			s5: { at: 2, presence: { addresses: ["OISYM9"] } },
		});
		writeFileSync(
			join(claims, "room-c.ended"),
			JSON.stringify({ s4: { at: 7, presence: { addresses: ["OISYM9"] } } }),
		);

		expect(goneElsewhere("OISYM9", claims)).toEqual({
			machine: "room-b",
			at: 2,
		});
	});

	// The node lays a session let go at the file's end, each beginning a
	// line of its own, so a write cut short tears only the last line.
	it("says the sessions whole before the tear of a file whose last write was cut short", () => {
		const whole = (at: number, address: string) =>
			JSON.stringify({ at, presence: { addresses: [address] } });
		writeFileSync(
			join(claims, "room-a.gone"),
			`{"s1":${whole(1, "OISYM9")},\n"s2":${whole(2, "HBZALA")},\n"s3":{"at":3,"presence":{"addresses":["XP2B6K"`,
		);

		expect(goneElsewhere("OISYM9", claims)).toEqual({
			machine: "room-a",
			at: 1,
		});
		expect(goneElsewhere("HBZALA", claims)).toEqual({
			machine: "room-a",
			at: 2,
		});
		expect(goneElsewhere("XP2B6K", claims)).toBeUndefined();
	});

	// A session says in its presence that its work is being carried, and
	// the node keeps that presence as its last once it lets it go.
	it("names the carry a session's last presence said its work was in", () => {
		goneOn("kestrel", {
			s1: {
				at: 300,
				presence: {
					addresses: ["OISYM9"],
					machine: "kestrel",
					carry: {
						to: "osprey",
						at: "2026-12-17T19:04:00.000Z",
						state: "carrying",
						since: "2026-12-17T19:05:00.000Z",
					},
				},
			},
		});

		expect(goneElsewhere("OISYM9", claims)).toEqual({
			machine: "kestrel",
			at: 300,
			carrying: { to: "osprey", since: "2026-12-17T19:05:00.000Z" },
		});
	});

	// An order waited on or refused never left, and a carry out of shape
	// says nothing a sender could act on.
	it.each([
		["waiting", "2026-12-17T19:05:00.000Z"],
		["refused", "2026-12-17T19:05:00.000Z"],
		["carrying", "five past seven"],
	])(
		"names no carry of a last presence whose order stood %s since %s",
		(state, since) => {
			goneOn("kestrel", {
				s1: {
					at: 300,
					presence: {
						addresses: ["OISYM9"],
						carry: {
							to: "osprey",
							at: "2026-12-17T19:04:00.000Z",
							state,
							since,
						},
					},
				},
			});

			expect(goneElsewhere("OISYM9", claims)).toEqual({
				machine: "kestrel",
				at: 300,
			});
		},
	);

	it("knows none where no node keeps a claims folder", () => {
		expect(goneElsewhere("OISYM9", join(claims, "absent"))).toBeUndefined();
	});
});

describe("wentAfter", () => {
	const gone = { machine: "room-a", at: Date.parse("2026-12-04T12:00:00Z") };

	it("says a session went after it spoke only where it went later", () => {
		expect(wentAfter(gone, "2026-12-04T11:59:59Z"), "before").toBe(true);
		expect(wentAfter(gone, "2026-12-04T12:00:00Z"), "the same time").toBe(
			false,
		);
	});

	it("takes a time it can't read as said by a session still there", () => {
		expect(wentAfter(gone, "not a time"), "a garbled time").toBe(false);
	});
});

describe("goneSince", () => {
	const gone = { machine: "room-a", at: Date.parse("2026-12-04T12:00:00Z") };
	const said = "2026-12-04T11:59:59Z";

	it("counts a session gone only once the node has kept it gone a while", () => {
		expect(
			goneSince(gone, said, gone.at + GONE_FOR_MS - 1),
			"a moment's gap",
		).toBe(false);
		expect(goneSince(gone, said, gone.at + GONE_FOR_MS), "kept gone").toBe(
			true,
		);
	});

	it("never counts a session gone before it spoke", () => {
		expect(
			goneSince(gone, "2026-12-04T12:00:01Z", gone.at + GONE_FOR_MS),
			"spoke after",
		).toBe(false);
	});
});

describe("nodeClaims", () => {
	it("is the home realm's node state, or another realm's by name", () => {
		mkdirSync(join(claims, "state"));
		const state = join(claims, "state");

		expect(
			nodeClaims({
				XDG_STATE_HOME: state,
				MYCELIUM_REALM: "work",
				PI_HOME_REALM: "work",
			}),
		).toBe(join(state, "mycelium", "claims"));
		expect(
			nodeClaims({
				XDG_STATE_HOME: state,
				MYCELIUM_REALM: "personal",
				PI_HOME_REALM: "work",
			}),
		).toBe(join(state, "mycelium", "personal", "claims"));
	});

	it("is the folder a machine names, as it names it, where it is absolute", () => {
		const env = {
			XDG_STATE_HOME: "/home/w/.local/state",
			MYCELIUM_REALM: "personal",
			PI_HOME_REALM: "work",
		};

		expect(
			nodeClaims({ ...env, MYCELIUM_CLAIMS: "/var/lib/mycelium-claims" }),
		).toBe("/var/lib/mycelium-claims");
		expect(nodeClaims({ ...env, MYCELIUM_CLAIMS: "claims" })).toBe(
			join("/home/w/.local/state", "mycelium", "personal", "claims"),
		);
		expect(nodeClaims({ ...env, MYCELIUM_CLAIMS: "" })).toBe(
			join("/home/w/.local/state", "mycelium", "personal", "claims"),
		);
	});
});
