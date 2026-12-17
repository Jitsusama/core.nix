/**
 * Resting a conversation the host still holds whose child was given up
 * before it ran there: its park marker is written naming this host's
 * wake file, as a park writes it, so a sender's wake reaches the watch
 * the host then keeps (F167). One a stopping host couldn't wake after
 * its child crashed mid-turn loses that marker, so the next start
 * resumes it (F139).
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { mkdir, mkdtemp, rm, utimes } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	leaveToStart,
	restGivenUp,
	restsOn,
} from "../../../host/engine/given-up.ts";
import {
	type ParkPresence,
	parkPresence,
} from "../../../host/engine/park-presence.ts";
import { parking } from "../../../host/engine/parking.ts";
import type { RosterEntry } from "../../../lib/core/session/roster.ts";
import {
	askWake,
	parkedPath,
	readParked,
	writeParked,
} from "../../../lib/internal/session/park.ts";
import { type Presence, presenceFileName } from "../../../lib/mesh/presence.ts";
import { until } from "../../support/until.ts";

const A = "a0000000-0000-4000-8000-000000000001";

/** Two boots' tokens, neither any machine's own. */
const THIS_BOOT = "0f1e2d3c-4b5a-4697-8887-766554433221";
const EARLIER_BOOT = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";

let dir: string;
beforeEach(async () => {
	dir = await mkdtemp(join(tmpdir(), "given-up-"));
});
afterEach(async () => {
	await rm(dir, { recursive: true, force: true });
});

/** The roster's entry for `A`, with a quest. */
function entry(): RosterEntry {
	return {
		sessionId: A,
		file: join(dir, `${A}.jsonl`),
		cwd: dir,
		attended: false,
		quest: "QEST-1",
		since: "2026-11-23T02:00:00.000Z",
	};
}

/** A host's parking, whose wakes `asking` hears, and where its markers lie. */
function hostParking(runs = false, presence?: ParkPresence) {
	const asking = vi.fn((_sessionId: string) => Promise.resolve());
	const parked = parking({
		stateDir: join(dir, "engine"),
		stop: async () => undefined,
		asking: () => asking,
		report: vi.fn(),
		...(presence ? { presence } : {}),
	});
	const takenOn: string[] = [];
	const parks = join(dir, "parks");
	const place = {
		runs: () => runs,
		wakeFile: (sessionId: string) => parked.wakeFile(sessionId),
		watches: (sessionId: string) => parked.watches(sessionId),
		takeOn: (held: RosterEntry) => {
			takenOn.push(held.sessionId);
			parked.rests(held.sessionId);
		},
		folder: parks,
		// A boot a second past the epoch, so a marker dated at the epoch is an
		// earlier boot's on any machine, the Mac's too, which says no boot.
		booted: () => 1000,
		pid: 31337,
	};
	return { asking, parked, takenOn, parks, place };
}

/** A's park naming `host`'s wake, as its own pi's park wrote it. */
const parkOf = (host: ReturnType<typeof hostParking>) => ({
	session: A,
	sessionFile: entry().file,
	cwd: dir,
	addresses: ["A1B2C3"],
	parkedAt: "2026-11-23T01:00:00.000Z",
	pid: 4242,
	wake: host.parked.wakeFile(A),
});

/** A read of a marker's file that a fault of the moment, `code`, stops. */
const unreadFor = (code: string) => (): never => {
	throw Object.assign(new Error(code), { code });
};

/** What a child that crashed mid-turn leaves in its presence: busy, its dead process named. */
const crashLeft: Presence = {
	session: A,
	addresses: ["1DZYLJ"],
	groups: [],
	worksOn: "",
	owns: [],
	busy: true,
	state: "busy",
	since: "2026-11-28T01:50:00.000Z",
	owner: { pid: 40, startedAt: 1000 },
	hosted: { host: "work-background", conversation: A },
	at: "2026-11-28T01:50:00.000Z",
};

describe("a given-up child's conversation, as its presence says", () => {
	/** A host whose parking says parks and wakes in presences under the case's folder. */
	async function speaking() {
		const presences = join(dir, "presence");
		await mkdir(presences, { recursive: true });
		const file = join(presences, presenceFileName(A));
		writeFileSync(file, JSON.stringify(crashLeft));
		const host = hostParking(
			false,
			parkPresence({ report: vi.fn(), dir: presences }),
		);
		const says = (): Presence => JSON.parse(readFileSync(file, "utf8"));
		return { host, says };
	}

	it("stands parked, with its wake, once the host rests it after its process ended, and wakes at a question's wake", async () => {
		const { host, says } = await speaking();

		restGivenUp(entry(), host.place);

		expect(says()).toMatchObject({
			busy: false,
			state: "parked",
			wake: host.parked.wakeFile(A),
		});
		expect(says().since, "no turn runs").toBeUndefined();
		expect(askWake(A, "2f95756a", host.parks), "a sender asked").toBe(true);
		await until("the question's wake to wake it", () =>
			host.asking.mock.calls.some(([id]) => id === A),
		);
		host.parked.unwatch(A);
	});

	it("reads running as a wake starts it, parked again where that wake left it resting", async () => {
		const { host, says } = await speaking();
		restGivenUp(entry(), host.place);

		const settled = host.parked.waking(A);
		expect(says().state, "running before its start passes its gates").toBe(
			"listening",
		);
		expect(says().wake).toBeUndefined();
		settled();
		expect(says(), "a wake that started nothing").toMatchObject({
			state: "parked",
			wake: host.parked.wakeFile(A),
		});

		const ran = host.parked.waking(A);
		host.parked.unwatch(A);
		ran();
		expect(says().state, "a wake that started it").toBe("listening");
	});
});

describe("the marker a host that starts rests a conversation on", () => {
	const WAKE = "/state/engine/a/wake";
	const WRITTEN = new Date("2026-12-16T09:00:00.000Z");

	/** A boot of this token, or none read, begun an hour either side of the marker. */
	const boot = (token: string | undefined, hoursBefore: number) => ({
		token: () => token,
		booted: () => WRITTEN.getTime() - hoursBefore * 3_600_000,
	});

	/** The conversation's marker, naming `wake` and `named`, dated {@link WRITTEN}. */
	const marked = async (named?: string, wake = WAKE): Promise<string> => {
		const parks = join(dir, "parks");
		writeParked(
			{
				session: A,
				sessionFile: entry().file,
				cwd: dir,
				addresses: [],
				parkedAt: WRITTEN.toISOString(),
				pid: 4242,
				wake,
				...(named === undefined ? {} : { boot: named }),
			},
			parks,
		);
		await utimes(parkedPath(A, parks), WRITTEN, WRITTEN);
		return parks;
	};

	it("is none a fault of the moment keeps from being read, which is said", async () => {
		const parks = await marked(THIS_BOOT);
		const said: string[] = [];
		const say = (line: string) => said.push(line);

		expect(
			restsOn(A, WAKE, parks, boot(THIS_BOOT, 1), say, unreadFor("EMFILE")),
			"rested on a marker unread",
		).toBe(false);
		expect(said).toEqual([
			`host: ${A}'s park marker couldn't be read for the moment, so nothing is rested on it. Said once, though others may follow.`,
		]);
		expect(
			restsOn(A, WAKE, parks, boot(THIS_BOOT, 1), say),
			"rested on once it reads",
		).toBe(true);
	});

	it("is one naming this boot's token, though the boot's time reads later than its file's", async () => {
		const parks = await marked(THIS_BOOT);

		expect(
			restsOn(A, WAKE, parks, boot(THIS_BOOT, -1)),
			"rested on, by its token",
		).toBe(true);
	});

	it("is none naming another boot's token, which that start resumes", async () => {
		const parks = await marked(EARLIER_BOOT);

		expect(
			restsOn(A, WAKE, parks, boot(THIS_BOOT, 1)),
			"rested on, though it names another boot",
		).toBe(false);
	});

	it("is none whose boot can't be judged now, which a moment on may read as an earlier boot's", async () => {
		const named = await marked(EARLIER_BOOT);
		expect(
			restsOn(A, WAKE, named, boot(undefined, 1), vi.fn()),
			"rested on, while this boot's token won't read",
		).toBe(false);

		const plain = await marked();
		expect(
			restsOn(
				A,
				WAKE,
				plain,
				{ token: () => THIS_BOOT, booted: () => undefined },
				vi.fn(),
			),
			"rested on, while the boot's time won't read",
		).toBe(false);
	});

	it("says why it resumes one whose boot can't be judged, and nothing of one it can judge", async () => {
		const say = vi.fn();
		const parks = await marked(EARLIER_BOOT);

		restsOn(A, WAKE, parks, boot(THIS_BOOT, 1), say);
		restsOn(A, "/elsewhere/wake", parks, boot(undefined, 1), say);
		expect(say, "another boot's, or another holder's").not.toHaveBeenCalled();

		restsOn(A, WAKE, parks, boot(undefined, 1), say);
		expect(say.mock.calls).toEqual([
			[
				`host: the boot of ${A}'s park marker can't be judged now, as while this boot's token won't read, so it is resumed rather than rested. Said once, though others may follow.`,
			],
		]);
	});

	it("is one naming no token that was written since the boot began, and none written before", async () => {
		const parks = await marked();

		expect(
			restsOn(A, WAKE, parks, boot(THIS_BOOT, 1)),
			"rested on, written since the boot began",
		).toBe(true);
		expect(
			restsOn(A, WAKE, parks, boot(THIS_BOOT, -1)),
			"rested on, written before the boot began",
		).toBe(false);
	});

	it("is none naming another holder's wake, or where there is none", async () => {
		const parks = await marked(THIS_BOOT, "/elsewhere/wake");

		expect(
			restsOn(A, WAKE, parks, boot(THIS_BOOT, 1)),
			"rested on, though another holder's wake is named",
		).toBe(false);
		expect(
			restsOn(A, WAKE, join(dir, "none"), boot(THIS_BOOT, 1)),
			"rested on, where no marker is",
		).toBe(false);
	});
});

describe("a given-up child's conversation", () => {
	it("rests under a marker naming the boot it is rested in, as a park's does", () => {
		const host = hostParking();
		const place = {
			...host.place,
			booted: { token: () => THIS_BOOT, booted: () => 1000 },
		};

		expect(restGivenUp(entry(), place), "rested").toBeUndefined();

		const written: { boot?: string } = JSON.parse(
			readFileSync(parkedPath(A, host.parks), "utf8"),
		);
		expect(written.boot).toBe(THIS_BOOT);
		host.parked.unwatch(A);
	});

	describe("whose marker names this host's wake and a boot that can't be judged now", () => {
		/** That marker, as its pi's park wrote it in some boot. */
		const untold = (host: ReturnType<typeof hostParking>, named?: string) => {
			const before = parkOf(host);
			writeParked(
				named === undefined ? before : { ...before, boot: named },
				host.parks,
			);
			return before;
		};
		const written = (host: ReturnType<typeof hostParking>): unknown =>
			JSON.parse(readFileSync(parkedPath(A, host.parks), "utf8"));

		it("is written again naming the boot it is rested in, keeping what its park said", () => {
			const host = hostParking();
			const before = untold(host);
			const place = {
				...host.place,
				booted: { token: () => THIS_BOOT, booted: () => undefined },
			};

			expect(restGivenUp(entry(), place), "rested").toBeUndefined();

			expect(written(host)).toEqual({ ...before, boot: THIS_BOOT });
			expect(host.takenOn).toEqual([A]);
			host.parked.unwatch(A);
		});

		it("names no boot where this boot's token won't read, so its new file's time judges it", () => {
			const host = hostParking();
			const before = untold(host, EARLIER_BOOT);
			const place = {
				...host.place,
				booted: { token: () => undefined, booted: () => 1000 },
			};

			expect(restGivenUp(entry(), place), "rested").toBeUndefined();

			expect(written(host), "the earlier boot's token gone").toEqual(before);
			expect(
				restsOn(A, before.wake, host.parks, place.booted),
				"rested on, by its new file's time",
			).toBe(true);
			host.parked.unwatch(A);
		});

		it("is taken back when taking it on fails, as any marker a rest wrote", () => {
			const host = hostParking();
			untold(host, EARLIER_BOOT);
			const place = {
				...host.place,
				booted: { token: () => undefined, booted: () => 1000 },
				takeOn: () => {
					throw new Error("no watch");
				},
			};

			expect(() => restGivenUp(entry(), place)).toThrow("no watch");

			expect(existsSync(parkedPath(A, host.parks)), "no marker left").toBe(
				false,
			);
		});

		it("is left, refused, where it names another holder's wake", () => {
			const host = hostParking();
			const elsewhere = {
				...untold(host),
				wake: join(dir, "other-host", A, "wake"),
				boot: EARLIER_BOOT,
			};
			writeParked(elsewhere, host.parks);
			const place = {
				...host.place,
				booted: { token: () => undefined, booted: () => 1000 },
			};

			expect(restGivenUp(entry(), place)).toBe(
				`its marker names another holder's wake, ${elsewhere.wake}`,
			);
			expect(written(host)).toEqual(elsewhere);
		});
	});

	it("rests with a park marker naming this host's wake file, and wakes at a sender's wake", async () => {
		const host = hostParking();

		expect(restGivenUp(entry(), host.place), "rested").toBeUndefined();

		const marker = readParked(A, host.parks);
		expect(marker, "its marker, as a park writes it").toMatchObject({
			session: A,
			sessionFile: entry().file,
			cwd: dir,
			quest: "QEST-1",
			pid: 31337,
			wake: host.parked.wakeFile(A),
		});
		expect(host.takenOn, "taken on as a resting one").toEqual([A]);
		expect(askWake(A, "2f95756a", host.parks), "a sender asked").toBe(true);
		await until("the sender's wake to wake it", () =>
			host.asking.mock.calls.some(([id]) => id === A),
		);
		host.parked.unwatch(A);
	});

	it("keeps a marker naming this host's wake already, resting it as restsParked would", () => {
		const host = hostParking();
		const before = parkOf(host);
		writeParked(before, host.parks);

		expect(restGivenUp(entry(), host.place)).toBeUndefined();

		expect(readParked(A, host.parks), "its own park's marker kept").toEqual(
			before,
		);
		expect(host.takenOn).toEqual([A]);
		host.parked.unwatch(A);
	});

	it("is refused, writing and watching nothing, while this host runs it", () => {
		const host = hostParking(true);

		expect(restGivenUp(entry(), host.place)).toBe("this host runs it now");

		expect(readParked(A, host.parks), "no marker written").toBeUndefined();
		expect(host.takenOn).toEqual([]);
	});

	it("is refused, leaving its marker, while another host's wake holds it", () => {
		const host = hostParking();
		const elsewhere = {
			session: A,
			sessionFile: entry().file,
			cwd: dir,
			addresses: [],
			parkedAt: "2026-11-23T01:00:00.000Z",
			pid: 4242,
			wake: join(dir, "other-host", A, "wake"),
		};
		writeParked(elsewhere, host.parks);

		expect(restGivenUp(entry(), host.place)).toBe(
			`its marker names another holder's wake, ${elsewhere.wake}`,
		);

		expect(readParked(A, host.parks), "the other host's marker").toEqual(
			elsewhere,
		);
		expect(host.takenOn).toEqual([]);
	});

	// F30: a holder of an earlier boot runs nothing now.
	it("writes over a marker from an earlier boot, naming this host's wake", async () => {
		const host = hostParking();
		writeParked(
			{
				session: A,
				sessionFile: entry().file,
				cwd: dir,
				addresses: [],
				parkedAt: "2026-11-20T01:00:00.000Z",
				pid: 4242,
				wake: join(dir, "other-host", A, "wake"),
			},
			host.parks,
		);
		const longAgo = new Date(0);
		await utimes(parkedPath(A, host.parks), longAgo, longAgo);

		expect(restGivenUp(entry(), host.place)).toBeUndefined();

		expect(readParked(A, host.parks)?.wake, "this host's wake").toBe(
			host.parked.wakeFile(A),
		);
		expect(host.takenOn).toEqual([A]);
		host.parked.unwatch(A);
	});

	// F25: a sender is never sent to a wake nothing watches.
	it("takes back the marker it wrote when taking it on fails", () => {
		const host = hostParking();
		const place = {
			...host.place,
			takeOn: () => {
				throw new Error("no watch");
			},
		};

		expect(() => restGivenUp(entry(), place)).toThrow("no watch");

		expect(readParked(A, host.parks), "no marker left").toBeUndefined();
	});

	it("keeps a marker it didn't write when taking it on fails", () => {
		const host = hostParking();
		const before = parkOf(host);
		writeParked(before, host.parks);
		const place = {
			...host.place,
			takeOn: () => {
				throw new Error("no watch");
			},
		};

		expect(() => restGivenUp(entry(), place)).toThrow("no watch");

		expect(readParked(A, host.parks), "its own park's marker").toEqual(before);
	});

	// A host out of file handles read its conversation's marker as none,
	// and a rest then wrote a new one over the park's own, naming no
	// address its pi said.
	it("writes nothing over a marker a fault of the moment keeps it from reading, and says why", () => {
		const host = hostParking();
		const before = parkOf(host);
		writeParked(before, host.parks);
		const place = { ...host.place, read: unreadFor("EMFILE") };

		expect(restGivenUp(entry(), place), "refused").toBe(
			"its marker couldn't be read for the moment, so it is left as it stands",
		);

		expect(readParked(A, host.parks), "its own park's marker").toEqual(before);
		expect(host.takenOn, "taken on by a marker unread").toEqual([]);
		expect(
			restGivenUp(entry(), host.place),
			"read at the next",
		).toBeUndefined();
		expect(readParked(A, host.parks), "and rested on as it was").toEqual(
			before,
		);
		host.parked.unwatch(A);
	});

	// F23, F26, F27: a wake's give-up keeps the sleeper that woke it, with
	// the refusal and carried calls it holds, and writes back the marker
	// its pi's start cleared, so a sender still finds where to wake it.
	it("keeps the watch that woke it, writing back only its marker", async () => {
		const host = hostParking();
		host.parked.rests(A);

		expect(restGivenUp(entry(), host.place), "rested").toBeUndefined();

		expect(host.takenOn, "not taken on again").toEqual([]);
		expect(readParked(A, host.parks)?.wake, "its marker back").toBe(
			host.parked.wakeFile(A),
		);
		expect(askWake(A, "2f95756a", host.parks), "a sender asked").toBe(true);
		await until("the sender's wake to reach the first watch", () =>
			host.asking.mock.calls.some(([id]) => id === A),
		);
		host.parked.unwatch(A);
	});
});

// F139: a stop that refused the wake of one whose child crashed mid-turn
// leaves it for the next start to resume, rather than resting it parked.
describe("a conversation left for the next start", () => {
	/** A marker for `A`, naming `wake`, dated this boot. */
	function markerNaming(wake: string) {
		return {
			session: A,
			sessionFile: entry().file,
			cwd: dir,
			addresses: [],
			parkedAt: "2026-11-23T01:00:00.000Z",
			pid: 4242,
			wake,
		};
	}

	it("loses the marker naming this host's wake, so the next start's restsParked declines it", () => {
		const host = hostParking();
		expect(restGivenUp(entry(), host.place)).toBeUndefined();

		expect(leaveToStart(entry(), host.place), "left").toBeUndefined();

		expect(readParked(A, host.parks), "no marker left").toBeUndefined();
		host.parked.unwatch(A);
	});

	it("is refused, leaving its marker, while another holder's wake holds it", () => {
		const host = hostParking();
		const elsewhere = markerNaming(join(dir, "other-host", A, "wake"));
		writeParked(elsewhere, host.parks);

		expect(leaveToStart(entry(), host.place)).toBe(
			`its marker names another holder's wake, ${elsewhere.wake}`,
		);

		expect(readParked(A, host.parks)).toEqual(elsewhere);
	});

	it("is refused, leaving its marker, while this host runs it", () => {
		const host = hostParking(true);
		const own = markerNaming(host.parked.wakeFile(A));
		writeParked(own, host.parks);

		expect(leaveToStart(entry(), host.place)).toBe("this host runs it now");

		expect(readParked(A, host.parks)).toEqual(own);
	});

	// F19 on #2423: a marker another holder writes once this host's was
	// read isn't the one cleared.
	it("leaves another holder's marker written as its own was checked", () => {
		const host = hostParking();
		const own = markerNaming(host.parked.wakeFile(A));
		writeParked(own, host.parks);
		const elsewhere = markerNaming(join(dir, "other-host", A, "wake"));
		const place = {
			...host.place,
			// Another holder parks it as this host asks where its wake is.
			wakeFile: (sessionId: string) => {
				writeParked(elsewhere, host.parks);
				return host.place.wakeFile(sessionId);
			},
		};

		expect(leaveToStart(entry(), place)).toBe(
			`its marker names another holder's wake, ${elsewhere.wake}`,
		);

		expect(readParked(A, host.parks), "the other holder's stands").toEqual(
			elsewhere,
		);
	});

	it("has nothing to clear where no marker stands", () => {
		const host = hostParking();

		expect(leaveToStart(entry(), host.place)).toBeUndefined();
	});
});
