/**
 * Whether a machine's node reads it as short of memory now, by an ask
 * to ease standing for any session there.
 */

import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { easeStands } from "../../../../lib/internal/session/ease-stands.ts";
import { EASE_LASTS_MS } from "../../../../lib/internal/session/park.ts";

const NOW = Date.parse("2026-12-17T04:00:00.000Z");

let folder: string;
const eased = (session: string, at: number) => {
	mkdirSync(join(folder, "ease"), { recursive: true });
	const file = join(folder, "ease", session);
	writeFileSync(file, "");
	utimesSync(file, at / 1000, at / 1000);
};

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "ease-stands-"));
});
afterEach(() => rmSync(folder, { recursive: true, force: true }));

describe("whether a machine reads as short of memory", () => {
	it("is so while its node's ask to ease stands for any session", () => {
		eased("tern", NOW - 60_000);
		expect(easeStands(folder, NOW), "an ask a minute old").toBe(true);
	});

	it("is not so with no ask written, or none at all", () => {
		expect(easeStands(folder, NOW), "no folder of asks").toBe(false);
		mkdirSync(join(folder, "ease"));
		expect(easeStands(folder, NOW), "an empty folder").toBe(false);
	});

	it("is not so once every ask has lapsed", () => {
		eased("tern", NOW - EASE_LASTS_MS - 1);
		eased("osprey", NOW - 2 * EASE_LASTS_MS);
		expect(easeStands(folder, NOW), "two asks, both lapsed").toBe(false);
	});
});
