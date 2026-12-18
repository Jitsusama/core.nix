/**
 * A host that follows what it would start says its way back before it
 * restarts itself: in the journal, after the restart's own line and
 * before the first step, on systemd's road and on a Mac's. Apart from
 * restart.test.ts, which is past its length.
 */
import { mkdtemp, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { followWhatStarts } from "../../../host/service/restart.ts";
import type { Systemctl } from "../../../host/service/what-starts.ts";
import { manualTimers } from "./support/manual-timers.ts";

const MB = 1024 * 1024;
const UNIT = "pi-host-work-attended.service";
const WAY_BACK = "It holds 1 conversation, 1 idle, and each can come back.";
/** The restart's own line, for a heap past half with all else at rest. */
const RESTARTING =
	"Restarting once every conversation settled, as its heap holds 2073 of the 4144 MB V8 allows, past half";

let dir: string;
// The probes this machine's own unit names, kept from every case.
const waitsOn = process.env.PI_HOST_RESTART_WAITS_ON;
beforeEach(async () => {
	delete process.env.PI_HOST_RESTART_WAITS_ON;
	dir = await realpath(await mkdtemp(join(tmpdir(), "h1-back-")));
	await writeFile(join(dir, "cgroup"), `0::/user.slice/app.slice/${UNIT}\n`);
});
afterEach(async () => {
	if (waitsOn === undefined) delete process.env.PI_HOST_RESTART_WAITS_ON;
	else process.env.PI_HOST_RESTART_WAITS_ON = waitsOn;
	await rm(dir, { recursive: true, force: true });
});

/**
 * Follow a host whose heap is past half, one conversation long idle, in
 * a tree no install moves, so only its heap has it restart: as the unit
 * `systemctl` names it the main process of, or as launchd's job when
 * `exitToRestart` is given.
 */
async function follow(road: {
	systemctl?: Systemctl;
	exitToRestart?: () => Promise<void>;
}) {
	const timers = manualTimers();
	const said: string[] = [];
	const serving = {
		held: () => [{ state: "idle" as const, since: "2026-11-10T19:00:00.000Z" }],
		restartComing: vi.fn(),
		stopping: () => false,
		wayBack: vi.fn(() => [WAY_BACK]),
	};
	await followWhatStarts({
		serving,
		background: () => 0,
		resting: () => true,
		report: (line) => {
			said.push(String(line));
		},
		root: dir,
		systemctl: road.systemctl ?? (async () => ""),
		cgroupFile: join(dir, "cgroup"),
		pid: 7,
		launchd: road.exitToRestart
			? {
					platform: "darwin",
					ppid: 1,
					service: "org.jitsusama.pi-host-work-attended",
				}
			: { platform: "linux", ppid: 0, service: undefined },
		...(road.exitToRestart ? { exitToRestart: road.exitToRestart } : {}),
		heap: () => ({ usedBytes: 2073 * MB, limitBytes: 4144 * MB }),
		timing: { after: timers.after, settledMs: 0 },
	});
	return { timers, said, serving };
}

/** systemd as the test has it: this process the unit's main one, and what a restart answers. */
function systemd(restart: () => Promise<string> = async () => "") {
	const calls: string[][] = [];
	const systemctl: Systemctl = async (args) => {
		calls.push([...args]);
		if (args.includes("--property=MainPID")) return "MainPID=7\n";
		if (args[0] === "show")
			return `NeedDaemonReload=no\nFragmentPath=${join(dir, UNIT)}\nDropInPaths=\n`;
		return args.includes("restart") ? restart() : "";
	};
	return { calls, systemctl };
}

describe("a host following what it would start", () => {
	it("says its way back before it asks systemd, then each step", async () => {
		const { calls, systemctl } = systemd();
		const { timers, said, serving } = await follow({ systemctl });

		await timers.fire();
		await vi.waitFor(() => expect(said).toHaveLength(4), { interval: 1 });

		expect(calls.at(-1)).toEqual(["--no-block", "restart", UNIT]);
		expect(serving.restartComing).toHaveBeenCalledExactlyOnceWith(true);
		expect(said).toEqual([
			RESTARTING,
			WAY_BACK,
			"Restart step: asking systemd for the restart, without waiting for it",
			"Restart step: systemd has the restart queued, and stops the host for it",
		]);
	});

	it("takes back that a restart is coming once systemd refuses it, so no window is told", async () => {
		const refused = new Error("Failed to restart: Access denied");
		const { systemctl } = systemd(() => Promise.reject(refused));
		const { timers, said, serving } = await follow({ systemctl });

		await timers.fire();
		await vi.waitFor(
			() => expect(serving.restartComing).toHaveBeenCalledTimes(2),
			{ interval: 1 },
		);

		expect(serving.restartComing.mock.calls).toEqual([[true], [false]]);
		expect(said.slice(0, 4)).toEqual([
			RESTARTING,
			WAY_BACK,
			"Restart step: asking systemd for the restart, without waiting for it",
			"Restart step: the restart was refused, so the host runs on and no window is told: Failed to restart: Access denied",
		]);
	});

	it("says its way back on a Mac before it stops to exit for launchd", async () => {
		const exits = vi.fn(async () => undefined);
		const { timers, said, serving } = await follow({ exitToRestart: exits });

		await timers.fire();
		await vi.waitFor(() => expect(exits).toHaveBeenCalledOnce(), {
			interval: 1,
		});

		expect(exits).toHaveBeenCalledOnce();
		expect(serving.restartComing).toHaveBeenCalledExactlyOnceWith(true);
		expect(said).toEqual([
			"The host follows its install as launchd's job org.jitsusama.pi-host-work-attended, exiting to be started again",
			RESTARTING,
			WAY_BACK,
			"Restart step: stopping as a stop signal would, to exit for launchd to start the host again",
		]);
	});
});
