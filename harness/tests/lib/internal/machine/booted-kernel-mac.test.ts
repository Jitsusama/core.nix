/**
 * The machine's own boot time on a Mac, which has no `/proc`: Apple's
 * sysctl is asked for `kern.boottime`, once a process. The platform,
 * the missing `/proc` and sysctl are stood in for, so the cases read
 * the same on any machine.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

/** What sysctl says, each command it was asked with, and how each ran. */
const kernel = vi.hoisted(() => ({
	said: "" as string | Error,
	asks: [] as string[][],
	how: [] as unknown[],
}));

vi.mock("node:fs", async (importOriginal) => {
	const fs = await importOriginal<typeof import("node:fs")>();
	return {
		...fs,
		readFileSync: vi.fn((path: unknown, ...rest: unknown[]) => {
			if (path === "/proc/stat") {
				throw Object.assign(new Error("no /proc"), { code: "ENOENT" });
			}
			return Reflect.apply(fs.readFileSync, fs, [path, ...rest]);
		}),
	};
});

vi.mock("node:child_process", async (importOriginal) => {
	const spawns = await importOriginal<typeof import("node:child_process")>();
	return {
		...spawns,
		execFileSync: vi.fn(
			(file: string, args: readonly string[], how: unknown) => {
				kernel.asks.push([file, ...args]);
				kernel.how.push(how);
				if (kernel.said instanceof Error) throw kernel.said;
				return kernel.said;
			},
		),
	};
});

/** A fresh copy of the module, loaded as on `platform`. */
async function bootedOn(platform: string): Promise<() => number | undefined> {
	Object.defineProperty(process, "platform", { value: platform });
	vi.resetModules();
	const { machineBooted } = await import(
		"../../../../lib/internal/machine/booted.ts"
	);
	return () => machineBooted();
}

describe("the kernel's boot time where there is no /proc", () => {
	const platform = process.platform;

	beforeEach(() => {
		kernel.said =
			"{ sec = 1796442559, usec = 815170 } Fri Dec  4 22:49:19 2026\n";
		kernel.asks.length = 0;
		kernel.how.length = 0;
		vi.useFakeTimers({ toFake: ["Date", "performance"] });
	});

	afterEach(() => {
		vi.useRealTimers();
		Object.defineProperty(process, "platform", { value: platform });
	});

	it("is what a Mac's sysctl says of kern.boottime, asked once however often it is asked", async () => {
		const booted = await bootedOn("darwin");

		expect({ said: [booted(), booted(), booted()], asks: kernel.asks }).toEqual(
			{
				said: [1796442559000, 1796442559000, 1796442559000],
				asks: [["/usr/sbin/sysctl", "-n", "kern.boottime"]],
			},
		);
	});

	it("asks sysctl for text, for 3 s at the most, its own complaints kept off the log", async () => {
		const booted = await bootedOn("darwin");
		booted();

		expect(kernel.how).toEqual([
			{ encoding: "utf8", timeout: 3000, stdio: ["ignore", "pipe", "ignore"] },
		]);
	});

	it("is nothing where a Mac's sysctl gives no answer in time, which is let be before it is asked again", async () => {
		kernel.said = Object.assign(new Error("spawnSync sysctl ETIMEDOUT"), {
			code: "ETIMEDOUT",
		});
		const booted = await bootedOn("darwin");

		expect({ said: [booted(), booted()], asks: kernel.asks.length }).toEqual({
			said: [undefined, undefined],
			asks: 1,
		});
	});

	it("is nothing on any other machine, which is asked nothing more", async () => {
		const booted = await bootedOn("freebsd");

		expect({ said: [booted(), booted()], asks: kernel.asks }).toEqual({
			said: [undefined, undefined],
			asks: [],
		});
	});
});
