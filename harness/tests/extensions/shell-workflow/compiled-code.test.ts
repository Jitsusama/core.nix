/**
 * A session starts the pass over the compiled code pis share as a run
 * of its own ends, apart from itself, where the folder's stamp says a
 * pass is due, and looks no more often than every ten minutes.
 */
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	agesCompiledCode,
	LOOKS_EVERY_MS,
	STARTS_EVERY_MS,
} from "../../../extensions/shell-workflow/compiled-code.ts";
import { sweepRuntimeCompiled } from "../../../lib/internal/fence/compile-cache-sweep.ts";
import {
	type CompiledCache,
	runtimeCodeCache,
	tempCodeCache,
} from "../../../lib/internal/fence/compiled-code.ts";
import {
	AGE_TEMP_EVERY_MS,
	ageTempCode,
} from "../../../lib/internal/fence/temp-code-aging.ts";
import { fakePi } from "../../support/fake-pi.ts";

let base = "";
let cache = "";
let runtime = "";

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "compiled-code-start-"));
	cache = join(base, "jiti");
	mkdirSync(cache);
	runtime = join(base, "pi-compile", "node");
	mkdirSync(runtime, { recursive: true });
});

afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** End runs of a session at each of `at`, and say how many passes it started. */
async function endsRuns(
	at: readonly number[],
	made: { caches?: readonly CompiledCache[]; start?: () => void } = {},
): Promise<number> {
	let started = 0;
	let now = 0;
	const pi = fakePi();
	agesCompiledCode(pi, {
		env: {},
		now: () => now,
		caches: () => made.caches ?? [tempCodeCache(cache)],
		start:
			made.start ??
			(() => {
				started += 1;
			}),
	});
	for (const moment of at) {
		now = moment;
		for (const handler of pi.recorded.handlers.get("agent_end") ?? []) {
			await handler({}, {});
		}
	}
	return started;
}

describe("a session, as a run of its ends", () => {
	it("holds its looks ten minutes apart, and its starts an hour", () => {
		expect(LOOKS_EVERY_MS).toBe(10 * 60 * 1000);
		expect(STARTS_EVERY_MS).toBe(60 * 60 * 1000);
	});

	it("starts one pass where one is due, however many runs end together", async () => {
		const now = Date.now();
		expect(await endsRuns([now, now + 1, now + 2])).toBe(1);
	});

	it("starts none within the hour of a pass, and one after it", async () => {
		const now = Date.now();
		await ageTempCode(cache, { now });

		expect(await endsRuns([now + AGE_TEMP_EVERY_MS - 1])).toBe(0);
		expect(await endsRuns([now + AGE_TEMP_EVERY_MS])).toBe(1);
	});

	it("looks again ten minutes on, and so starts the pass that came due meanwhile", async () => {
		const now = Date.now();
		await ageTempCode(cache, { now: now - AGE_TEMP_EVERY_MS + 60_000 });

		expect(
			await endsRuns([now, now + 60_000, now + LOOKS_EVERY_MS - 1]),
			"the first look found none due, and the next two came too soon",
		).toBe(0);
		expect(await endsRuns([now, now + 60_000, now + LOOKS_EVERY_MS])).toBe(1);
	});

	it("starts one where node's cache in the runtime folder is due, though the temporary folder's is not", async () => {
		const now = Date.now();
		await ageTempCode(cache, { now });
		const both = [tempCodeCache(cache), runtimeCodeCache(runtime)];

		expect(
			await endsRuns([now + 1], { caches: both }),
			"the runtime folder's was never swept",
		).toBe(1);

		await sweepRuntimeCompiled(runtime, { now });
		expect(
			await endsRuns([now + 1], { caches: both }),
			"both began a pass within the hour",
		).toBe(0);
	});

	it("starts none where no cache stands", async () => {
		expect(
			await endsRuns([Date.now()], {
				caches: [
					tempCodeCache(join(base, "none")),
					runtimeCodeCache(join(base, "none", "node")),
				],
			}),
		).toBe(0);
	});

	it("ends its run as ever where the start throws", async () => {
		expect(
			await endsRuns([Date.now()], {
				start: () => {
					throw new Error("no such program");
				},
			}),
		).toBe(0);
	});

	it("starts none in a pi a session's command started, which ends with it", () => {
		const pi = fakePi();
		agesCompiledCode(pi, {
			env: { PI_BASH_CALL: "call-1" },
			caches: () => [tempCodeCache(cache)],
		});
		expect(pi.recorded.handlers.get("agent_end") ?? []).toEqual([]);
	});
});
