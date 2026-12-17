/**
 * Which live sessions warm their parked neighbours, as each says it in
 * a folder: another's word stands while it is fresh and of the same
 * budget, and goes as that session takes it away.
 */

import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	NEIGHBOUR_FRESH_MS,
	NEIGHBOUR_LOOK_MS,
	neighbourLooks,
	STAND_DOWN_MS,
	saysMissed,
	saysNeighbour,
	stoodDown,
	sweepNeighbours,
	unsaysNeighbour,
} from "../../../../lib/internal/cache/neighbours.ts";

const TERN = "01a27d63-0000-7000-8000-00000000tern";
const OSPREY = "01a27d63-0000-7000-8000-000000osprey";
const SKIFF = "01a27d63-0000-7000-8000-0000000skiff";
const NOW = Date.parse("2026-12-17T12:00:00.000Z");

let dir: string;
beforeEach(() => {
	dir = join(mkdtempSync(join(tmpdir(), "neighbours-")), "warming-neighbours");
});
afterEach(() => rmSync(join(dir, ".."), { recursive: true, force: true }));

describe("the sessions that say they warm their parked neighbours", () => {
	it("say none looks where nobody has said so, or only the asker has", () => {
		expect(neighbourLooks(TERN, null, dir, NOW), "no folder").toBe(false);
		saysNeighbour(TERN, null, dir, NOW);
		expect(neighbourLooks(TERN, null, dir, NOW), "its own word").toBe(false);
	});

	it("say another looks while its word is fresh, and not once it is stale", () => {
		saysNeighbour(OSPREY, null, dir, NOW);
		const late = NOW + NEIGHBOUR_FRESH_MS;
		expect(neighbourLooks(TERN, null, dir, late), "still fresh").toBe(true);
		expect(neighbourLooks(TERN, null, dir, late + 1), "stale").toBe(false);
		saysNeighbour(OSPREY, null, dir, late);
		expect(neighbourLooks(TERN, null, dir, late + 1), "said again").toBe(true);
	});

	it("keep a word fresh through one look that ran late", () => {
		expect(NEIGHBOUR_FRESH_MS).toBeGreaterThanOrEqual(2 * NEIGHBOUR_LOOK_MS);
	});

	it("count only a session drawing on the same budget", () => {
		saysNeighbour(OSPREY, "harbour", dir, NOW);
		expect(neighbourLooks(TERN, null, dir, NOW), "the default").toBe(false);
		expect(neighbourLooks(TERN, "skiff", dir, NOW), "another").toBe(false);
		expect(neighbourLooks(TERN, "harbour", dir, NOW), "the same").toBe(true);
	});

	it("lose a session's word as it takes it away", () => {
		saysNeighbour(OSPREY, null, dir, NOW);
		unsaysNeighbour(OSPREY, null, dir);
		expect(neighbourLooks(TERN, null, dir, NOW), "once unsaid").toBe(false);
		unsaysNeighbour(OSPREY, null, dir);
	});

	it("stand a budget's sessions down once three warms missed within the hour", () => {
		saysNeighbour(OSPREY, null, dir, NOW);
		saysMissed(OSPREY, null, dir, NOW);
		saysMissed(SKIFF, null, dir, NOW + 1);
		expect(stoodDown(null, dir, NOW + 2), "two misses").toBe(false);
		expect(neighbourLooks(TERN, null, dir, NOW + 2), "still").toBe(true);

		saysMissed(SKIFF, "harbour", dir, NOW + 2);
		expect(stoodDown(null, dir, NOW + 3), "another's miss").toBe(false);
		saysMissed(TERN, null, dir, NOW + 3);
		expect(stoodDown(null, dir, NOW + 4), "three misses").toBe(true);
		expect(stoodDown("harbour", dir, NOW + 4), "another").toBe(false);
		saysNeighbour(OSPREY, null, dir, NOW + 4);
		expect(neighbourLooks(TERN, null, dir, NOW + 4), "none").toBe(false);

		const later = NOW + STAND_DOWN_MS + 1;
		expect(stoodDown(null, dir, later), "the first lapsed").toBe(false);
	});

	it("sweep what a session that went without a word left behind", () => {
		saysNeighbour(OSPREY, null, dir, NOW);
		saysNeighbour(TERN, null, dir, NOW + 30 * 60_000);
		saysMissed(OSPREY, null, dir, NOW);
		sweepNeighbours(null, dir, NOW + 61 * 60_000);
		expect(readdirSync(join(dir, "_default"))).toEqual([TERN]);
		expect(readdirSync(join(dir, "_missed-_default"))).toEqual([]);
		sweepNeighbours("harbour", dir, NOW);
	});
});
