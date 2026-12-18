import {
	mkdtempSync,
	renameSync,
	rmSync,
	unlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

/** How long the first holder keeps the lock for the second to try it. */
const HELD_MS = 500;

type Lock = typeof import("../../../lib/core/internal/file-lock.ts");

// A writer kept out tries the lock again in its own time, 20 ms after
// its last try ended on a machine with room and far later on a busy
// one. Each try is counted as it begins, so a case waits for the writer
// to have looked rather than for a time a look is taken to fit in.
const tries = vi.hoisted(() => ({
	begun: 0,
	awaited: [] as { readonly at: number; readonly tell: () => void }[],
}));
vi.mock("node:fs/promises", async (original) => {
	const fs = await original<typeof import("node:fs/promises")>();
	return {
		...fs,
		open: (...args: Parameters<typeof fs.open>) => {
			if (args[1] === "wx") {
				tries.begun += 1;
				const due = tries.awaited.filter((one) => one.at <= tries.begun);
				tries.awaited = tries.awaited.filter((one) => one.at > tries.begun);
				for (const one of due) one.tell();
			}
			return fs.open(...args);
		},
	};
});

/**
 * Once a writer kept out has seen the lock as it stands now: the try it
 * begins next may be one whose look was under way before the lock last
 * changed, so the one after that beginning says a whole look followed.
 * Sooner where every one of `writers` has ended, after which nobody
 * looks.
 */
function looked(...writers: Promise<unknown>[]): Promise<void> {
	const at = tries.begun + 2;
	const tried = new Promise<void>((tell) => {
		tries.awaited.push({ at, tell });
	});
	if (writers.length === 0) return tried;
	const ended = Promise.all(
		writers.map((one) =>
			one.then(
				() => undefined,
				() => undefined,
			),
		),
	).then(() => undefined);
	return Promise.race([tried, ended]);
}

/**
 * A new holder in the last one's place: what many rounds taking the
 * line in turn look like to one waiting on it. Made at the faked date,
 * as a real one is made at the real one, so it is never stale, and
 * moved over the last holder's in one step: a lock freed and then
 * taken is free for a moment, in which the waiting writer's try takes
 * it.
 */
function handedOn(lockPath: string): void {
	const next = `${lockPath}.next`;
	writeFileSync(next, String(process.ppid));
	const made = new Date();
	utimesSync(next, made, made);
	renameSync(next, lockPath);
}

/** A fresh copy of the module, as pi loads one for each conversation. */
async function loadedAgain(): Promise<Lock> {
	vi.resetModules();
	return import("../../../lib/core/internal/file-lock.ts");
}

describe("withFileLock", () => {
	let dir: string;

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "file-lock-"));
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	it("keeps two copies of itself in one process from writing at once", async () => {
		const first = await loadedAgain();
		const second = await loadedAgain();
		const path = join(dir, "record.json");
		const said: string[] = [];
		let secondIn: () => void = () => undefined;
		const secondEntered = new Promise<void>((done) => {
			secondIn = done;
		});
		let secondWrote: Promise<void> | undefined;

		await first.withFileLock(path, async () => {
			said.push("first in");
			secondWrote = second.withFileLock(path, async () => {
				said.push("second in");
				secondIn();
			});
			await Promise.race([
				secondEntered,
				// A real pause is the point: nothing says the second stayed out,
				// so the first holds long enough for it to take a lock it judged
				// stale, and lets go at once if it does.
				new Promise((done) => setTimeout(done, HELD_MS)),
			]);
			said.push("first out");
		});
		await secondWrote;

		expect(said, "the second writes only once the first is done").toEqual([
			"first in",
			"first out",
			"second in",
		]);
	});

	it("says a lock a live process keeps past the wait is held, in a way any copy reads", async () => {
		const lock = await loadedAgain();
		const other = await loadedAgain();
		const path = join(dir, "record.json");
		// The parent runs as long as this test does, and is not this pid.
		writeFileSync(`${path}.lock`, String(process.ppid));
		// Only the date is faked, so the lock's own retries still run.
		vi.useFakeTimers({ toFake: ["Date"] });
		try {
			const written = lock.withFileLock(path, async () => "written");
			const failed = written.then(
				() => undefined,
				(error: unknown) => error,
			);
			// The first attempt fixes its deadline before the date passes it.
			await looked(written);
			vi.setSystemTime(Date.now() + 11_000);
			const error = await failed;

			expect(String(error), "it wrote, or failed some other way").toMatch(
				/has been held for over 10s/,
			);
			expect(other.isLockHeld(error), "another copy can't tell").toBe(true);
			expect(
				lock.isLockHeld(new Error("EACCES: permission denied")),
				"any failure reads as a held lock",
			).toBe(false);
		} finally {
			vi.useRealTimers();
		}
	});

	it("keeps waiting while the lock changes hands, and says a line that never lets it in is busy", async () => {
		const lock = await loadedAgain();
		const path = join(dir, "record.json");
		const lockPath = `${path}.lock`;
		writeFileSync(lockPath, String(process.ppid));
		vi.useFakeTimers({ toFake: ["Date"] });
		try {
			const watched = (written: Promise<string>) => {
				const seen: { settled: unknown; readonly ended: Promise<void> } = {
					settled: "waiting",
					ended: written.then(
						(value) => {
							seen.settled = value;
						},
						(error: unknown) => {
							seen.settled = error;
						},
					),
				};
				return seen;
			};
			const first = watched(lock.withFileLock(path, async () => "written"));
			// Queued behind the first in this process, from the same moment.
			const second = watched(lock.withFileLock(path, async () => "written"));
			// Whichever writer is at the lock sees what the step before did.
			const look = () => looked(first.ended, second.ended);
			await look();
			// Steps under the 30 s that makes a lock stale, so no retry caught
			// mid-look can judge a holder gone.
			for (let hand = 0; hand < 7; hand += 1) {
				vi.setSystemTime(Date.now() + 8_000);
				handedOn(lockPath);
				await look();
			}
			expect(
				first.settled,
				"56 s of holders 8 s each counted as one held past 10 s, or as busy",
			).toBe("waiting");

			vi.setSystemTime(Date.now() + 8_000);
			handedOn(lockPath);
			await first.ended;
			expect(
				String(first.settled),
				"it wrote, or blamed one holder, past 64 s",
			).toMatch(/changed hands 8 times/);
			expect(
				lock.isLockHeld(first.settled),
				"a busy line reads as broken",
			).toBe(true);
			await second.ended;
			expect(
				lock.isLockHeld(second.settled),
				"the writer queued behind it took a bound of its own",
			).toBe(true);
		} finally {
			vi.useRealTimers();
		}
	});

	it("writes once the holders stop taking the lock", async () => {
		const lock = await loadedAgain();
		const path = join(dir, "record.json");
		const lockPath = `${path}.lock`;
		writeFileSync(lockPath, String(process.ppid));
		vi.useFakeTimers({ toFake: ["Date"] });
		try {
			const written = lock.withFileLock(path, async () => "written");
			// The writer sees each step before the next is taken.
			await looked(written);
			vi.setSystemTime(Date.now() + 8_000);
			handedOn(lockPath);
			await looked(written);
			vi.setSystemTime(Date.now() + 8_000);
			// Seen 16 s after the writer asked, past the 10 s one holder may keep it.
			await looked(written);
			unlinkSync(lockPath);

			await expect(written).resolves.toBe("written");
		} finally {
			vi.useRealTimers();
		}
	});

	it("takes over a lock an earlier process with this pid left", async () => {
		const lock = await loadedAgain();
		const path = join(dir, "record.json");
		writeFileSync(`${path}.lock`, String(process.pid));

		await expect(lock.withFileLock(path, async () => "written")).resolves.toBe(
			"written",
		);
	});
});
