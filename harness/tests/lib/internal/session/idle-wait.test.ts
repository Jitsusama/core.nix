/**
 * How long the idle clock waits before it parks a session: what its
 * switch says, less the sessions the switch keeps awake by name.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	idleWait,
	KEPT_AWAKE,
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
