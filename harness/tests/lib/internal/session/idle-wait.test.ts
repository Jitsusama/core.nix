/**
 * How long the idle clock waits before it parks a session: what its
 * switch says, less the sessions the switch keeps awake by name.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	saysNeighbour,
	unsaysNeighbour,
} from "../../../../lib/internal/cache/neighbours.ts";
import {
	idleWait,
	KEPT_AWAKE,
	KEPT_WARM,
} from "../../../../lib/internal/session/idle-wait.ts";
import {
	NAMED_PARK_AFTER_MS,
	PARK_AFTER_MS,
} from "../../../../lib/internal/session/park.ts";

const TERN = "01a27d63-0000-7000-8000-00000000tern";
const OSPREY = "01a27d63-0000-7000-8000-000000osprey";

let dir: string;
let path: string;
const says = (...lines: string[]) => writeFileSync(path, lines.join("\n"));
const waits = (session: string, env: NodeJS.ProcessEnv = {}) =>
	idleWait(session, { env, switchPath: path });

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "idle-wait-"));
	path = join(dir, "switch");
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe("how long the idle clock waits before it parks a session", () => {
	it("waits as the switch says where nothing keeps the session awake", () => {
		says("on");
		expect(waits(TERN).due(), "the switch on").toBe(PARK_AFTER_MS);
		says("on", TERN);
		expect(waits(TERN).due(), "a session it names").toBe(NAMED_PARK_AFTER_MS);
		says("off");
		expect(waits(TERN).due(), "the switch off").toBeUndefined();
	});

	it("parks no session the switch keeps awake by name, and every other", () => {
		says("on", `awake ${TERN}`);
		expect(waits(TERN).due(), "the one kept awake").toBeUndefined();
		expect(waits(OSPREY).due(), "another").toBe(PARK_AFTER_MS);
		says("on", TERN, `awake   ${TERN}`);
		expect(waits(TERN).due(), "kept awake and named to park").toBeUndefined();
		says(`awake ${TERN}`);
		expect(
			waits(TERN, { PI_PARK: "on" }).due(),
			"kept awake under PI_PARK=on",
		).toBeUndefined();
	});

	it("parks none by the clock where a line keeping one awake can't be read", () => {
		says("on", "awake");
		expect(waits(OSPREY).due(), "no session named").toBeUndefined();
		says("on", `awake ${TERN} ${OSPREY}`);
		expect(waits(OSPREY).due(), "two named on one line").toBeUndefined();
	});

	it("reads the switch at each ask, so a line written keeps a running session", () => {
		says("on");
		const running = waits(TERN);
		expect(running.due(), "before the line").toBe(PARK_AFTER_MS);
		says("on", `awake ${TERN}`);
		expect(running.due(), "after it").toBeUndefined();
	});

	it("answers its person's own Park by the switch alone", () => {
		says("on", `awake ${TERN}`);
		expect(waits(TERN).due(true)).toBe(PARK_AFTER_MS);
	});

	it("says what keeps it from the clock, and nothing where parking is off", () => {
		says("on", `awake ${TERN}`);
		expect(waits(TERN).kept(), "kept awake by name").toBe(KEPT_AWAKE);
		expect(waits(OSPREY).kept(), "another").toBeUndefined();
		says("off", `awake ${TERN}`);
		expect(waits(TERN).kept(), "parking off").toBeUndefined();
	});
});

describe("the idle clock and a session that keeps its own cache warm", () => {
	const NOW = Date.parse("2026-12-17T08:00:00.000Z");
	const HOUR = 60 * 60_000;
	/** A plain pi's wait at `now`, its cache kept warm until `until`. */
	const warmed = (
		until: number | undefined,
		more: {
			now?: number;
			hosted?: boolean;
			env?: NodeJS.ProcessEnv;
			neighbours?: () => boolean;
		} = {},
	) =>
		idleWait(TERN, {
			env: more.env ?? {},
			switchPath: path,
			folder: dir,
			now: () => more.now ?? NOW,
			hosted: () => more.hosted ?? false,
			...(more.neighbours ? { neighbours: more.neighbours } : {}),
			warmUntil: (now) =>
				until !== undefined && until > now ? until : undefined,
		});

	it("parks no plain pi while its own warming keeps its cache, and says why", () => {
		says("on");
		const wait = warmed(NOW + HOUR);
		expect(wait.due(), "held from the clock").toBeUndefined();
		expect(wait.kept(), "its awake note").toBe(KEPT_WARM);
	});

	it("parks it at the usual wait once the entry it kept has lapsed", () => {
		says("on");
		expect(warmed(NOW + HOUR, { now: NOW + HOUR }).due()).toBe(PARK_AFTER_MS);
		expect(warmed(undefined).due(), "one that warms nothing").toBe(
			PARK_AFTER_MS,
		);
	});

	it("parks a session the switch names at its two minutes all the same", () => {
		says("on", TERN);
		const wait = warmed(NOW + HOUR);
		expect(wait.due(), "named").toBe(NAMED_PARK_AFTER_MS);
		expect(wait.kept(), "no note of the cache").toBeUndefined();
	});

	it("parks a conversation a pi host runs, since the host warms it on", () => {
		says("on");
		expect(warmed(NOW + HOUR, { hosted: true }).due()).toBe(PARK_AFTER_MS);
	});

	it("parks one its node asked to ease, since memory short outranks the cache", () => {
		says("on");
		mkdirSync(join(dir, "ease"));
		writeFileSync(join(dir, "ease", TERN), "");
		expect(warmed(Date.now() + HOUR, { now: Date.now() }).due()).toBe(
			PARK_AFTER_MS,
		);
	});

	it("parks it at the usual wait where a live neighbour warms the parked", () => {
		says("on");
		const wait = warmed(NOW + HOUR, { neighbours: () => true });
		expect(wait.due(), "its carry is warmed on").toBe(PARK_AFTER_MS);
		expect(wait.kept(), "no note of the cache").toBeUndefined();
	});

	it("reads who warms the parked from what sessions on its budget say", () => {
		says("on");
		const wait = warmed(NOW + HOUR, { env: { PI_BUDGET: "harbour" } });
		saysNeighbour(OSPREY, null);
		expect(wait.kept(), "one on another budget looks").toBe(KEPT_WARM);
		saysNeighbour(TERN, "harbour");
		expect(wait.kept(), "only it looks").toBe(KEPT_WARM);
		saysNeighbour(OSPREY, "harbour");
		expect(wait.due(), "one on its budget looks").toBe(PARK_AFTER_MS);
		unsaysNeighbour(OSPREY, "harbour");
		expect(wait.kept(), "that one stopped").toBe(KEPT_WARM);
		unsaysNeighbour(OSPREY, null);
		unsaysNeighbour(TERN, "harbour");
	});

	it("holds neither its person's own Park nor a switch that parks none", () => {
		says("on");
		expect(warmed(NOW + HOUR).due(true), "their own Park").toBe(PARK_AFTER_MS);
		says("off");
		expect(warmed(NOW + HOUR).kept(), "parking off").toBeUndefined();
	});
});
