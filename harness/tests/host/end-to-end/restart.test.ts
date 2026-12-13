/**
 * E4: a host killed and started again keeps each conversation's address
 * and its stored results. One conversation stores a query's rows under a
 * handle; the host is killed outright, as a crash or an OOM kill would;
 * once a new host has resumed both, a steer to the address it had before
 * reaches it, and its query of the handle cited before the kill answers.
 * Neither is ever started a second time, while the host is dead or after
 * it is back: the launcher's Reopen Them All, as the next boot's restore
 * file would give it (support/reopen.ts), opens only a viewer of each,
 * marked hosted, so each gets its window back with no second pi, and
 * `quest reopen-sessions` names neither.
 *
 * E34: a conversation whose engine folder went resumes on its log. A
 * host keeps each conversation's durable store in a folder of its own
 * and a sweep takes that folder once no host has held the
 * conversation for a week. Here it goes at the worst moment there is,
 * with the host killed and the conversation still held: the new host
 * resumes it idle, giving it no run again, makes its store anew, and
 * a query of the handle cited before the kill still answers, since
 * stored results lie in a store of their own.
 *
 * E35: a conversation its host let go, whose engine folder a pass
 * took, opens again in that host. The folder goes here as it goes on
 * a machine: the pass itself takes it (lib/core/session/
 * engine-pass.ts), a fortnight on by its clock, told what is held by
 * the host's own list, since the sealed engine keeps its folders
 * under no key a roster names. Taken up again from its log, the
 * conversation's store is made anew, a query of the handle cited
 * before answers, and the host writes nothing more of a fault. A
 * conversation that never parked stages no whole write in its
 * folder, since a park's kept providers and calls are what stage
 * one, so the folder those leave is engine-pass.test.ts's to prove
 * with the host's own writer, not this case's.
 *
 * The steer is written into the inbox as the launcher writes one, so
 * this needs no mycelium node. Runs on the host's pi, as
 * support/host-pi.ts finds it, skipped saying why without one.
 */

import { existsSync } from "node:fs";
import { mkdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import {
	sightEngineFolders,
	takeEngineFolders,
} from "../../../lib/core/session/engine-pass.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { type HostProcess, startPiHost } from "./support/host-process.ts";
import {
	onHostPi,
	ROUND_TRIP_MS,
	repliesIn,
	steerInbox,
	textOf,
	toolAnswer,
	turnEnded,
	untilAnswered,
} from "./support/hosted-case.ts";
import { launcherReopens, nextBootRestore } from "./support/reopen.ts";
import { REOPEN, SCRIPTED, STORE } from "./support/scripted-model.ts";
import { type Seal, seal } from "./support/seal.ts";

/** A day, in milliseconds. */
const DAY = 86_400_000;

/** A handle as the store mints it, cited in spend's answer. */
const HANDLE = /result-[0-9a-f]{16}/;

let sealed: Seal;
let hosts: HostProcess[] = [];
beforeEach(async () => {
	sealed = await seal();
	hosts = [];
});
afterEach(async () => {
	for (const host of hosts) await host.kill();
	await sealed.dispose();
});

/** What every host started here wrote, for a failure. */
function said(): string {
	return hosts
		.map((host, at) => `Host ${at + 1} wrote:\n${host.errors()}`)
		.join("\n");
}

it(
	"E4: a killed host's conversations keep their addresses and handles",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const start = async () => {
				const host = await startPiHost(sealed, pi);
				hosts.push(host);
				return host;
			};
			const first = await start();
			for (const folder of ["a", "b"])
				await mkdir(join(sealed.home, folder), { recursive: true });
			const b = await first.open(join(sealed.home, "b"), { model: SCRIPTED });
			const a = await first.open(join(sealed.home, "a"), {
				model: SCRIPTED,
				first: STORE,
			});
			const cited = () => HANDLE.exec(toolAnswer(a.file, "spend") ?? "")?.[0];
			// Killed before its turn's last reply, the log stops on spend's
			// result, which the restart's cut-off reads as a run to give again:
			// it re-sends `store`, and the steered query below lands in that
			// same turn. Only the kill is under test, so it waits for the turn.
			await untilAnswered(
				"the first conversation cites a handle and ends its turn",
				async () => Boolean(cited()) && turnEnded(a.file),
			).catch((error: unknown) => {
				throw new Error(`${String(error)}\na: ${textOf(a.file)}`);
			});
			const handle = cited() ?? "";

			const ids = [a.sessionId, b.sessionId].sort();
			const onlyViewed = (when: string) => {
				const restore = nextBootRestore(sealed);
				const ours = restore.sessions.filter((one) => ids.includes(one.id));
				expect(
					ours.map((one) => [one.id, one.hosted]).sort(),
					`${when}, the next boot's restore file marks both hosted: ${JSON.stringify(restore)}`,
				).toEqual(ids.map((id) => [id, true]));
				expect(
					launcherReopens(restore)
						.filter((one) => ids.includes(one.id))
						.map((one) => [one.id, one.opens])
						.sort(),
					`${when}, the launcher opens only a viewer of each, no second pi`,
				).toEqual(ids.map((id) => [id, "viewer"]));
			};

			await first.kill();
			onlyViewed("With the host dead");
			const second = await start();
			await untilAnswered("the new host resumes both", async () => {
				const held = (await second.list()).map((one) => one.sessionId);
				return held.includes(a.sessionId) && held.includes(b.sessionId);
			});
			onlyViewed("With the host back");
			await steerInbox(sealed, sessionAddress(b.sessionId), REOPEN);
			await untilAnswered(
				"reopen-sessions answers",
				async () => toolAnswer(b.file, "quest") !== undefined,
			).catch((error: unknown) => {
				throw new Error(`${String(error)}\nb: ${textOf(b.file)}`);
			});
			const reopen = toolAnswer(b.file, "quest") ?? "";
			for (const id of ids)
				expect(reopen, "reopen-sessions names no hosted session").not.toContain(
					id,
				);

			await steerInbox(sealed, sessionAddress(a.sessionId), `query ${handle}`);
			await untilAnswered(
				"the handle answers after the restart",
				async () => toolAnswer(a.file, "result_query") !== undefined,
				ROUND_TRIP_MS,
			).catch((error: unknown) => {
				throw new Error(`${String(error)}\na: ${textOf(a.file)}`);
			});
			expect(toolAnswer(a.file, "result_query")).toMatch(/^50 matches\./);
		});
	},
	// Two hosts' starts, a resume of both conversations, and three round trips.
	ROUND_TRIP_MS * 5,
);

it(
	"E34: a conversation whose engine folder went resumes idle on its log",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const start = async () => {
				const host = await startPiHost(sealed, pi);
				hosts.push(host);
				return host;
			};
			const first = await start();
			await mkdir(join(sealed.home, "a"), { recursive: true });
			const a = await first.open(join(sealed.home, "a"), {
				model: SCRIPTED,
				first: STORE,
			});
			const cited = () => HANDLE.exec(toolAnswer(a.file, "spend") ?? "")?.[0];
			// Its turn ended, so the restart has no cut-off run to give again:
			// only the missing store is under test.
			await untilAnswered(
				"the conversation cites a handle and ends its turn",
				async () => Boolean(cited()) && turnEnded(a.file),
			).catch((error: unknown) => {
				throw new Error(`${String(error)}\na: ${textOf(a.file)}`);
			});
			const handle = cited() ?? "";
			const replies = repliesIn(a.file);

			await first.kill();
			// Where the sealed engine keeps it (support/pi-engine.ts).
			const folder = join(
				sealed.home,
				".local",
				"state",
				"host-engine",
				a.sessionId,
			);
			const store = join(folder, "durable.sqlite");
			expect(existsSync(store), `its store stood at ${store}`).toBe(true);
			await rm(folder, { recursive: true, force: true });

			const second = await start();
			await untilAnswered("the new host resumes it", async () =>
				(await second.list()).some((one) => one.sessionId === a.sessionId),
			);
			await steerInbox(sealed, sessionAddress(a.sessionId), `query ${handle}`);
			await untilAnswered(
				"the handle answers on a store made anew, and the turn ends",
				async () =>
					toolAnswer(a.file, "result_query") !== undefined && turnEnded(a.file),
				ROUND_TRIP_MS,
			).catch((error: unknown) => {
				throw new Error(`${String(error)}\na: ${textOf(a.file)}`);
			});
			expect(toolAnswer(a.file, "result_query")).toMatch(/^50 matches\./);
			expect(existsSync(store), "its store, made anew").toBe(true);
			// The query's call and its answer, and no run of the first words
			// given again, which would say two more.
			expect(
				repliesIn(a.file) - replies,
				`the replies since the kill: ${textOf(a.file)}`,
			).toBeLessThanOrEqual(2);
		});
	},
	// Two hosts' starts, a resume and two round trips.
	ROUND_TRIP_MS * 4,
);

it(
	"E35: a conversation let go, its engine folder taken by a pass, opens again on a store made anew",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const host = await startPiHost(sealed, pi);
			hosts.push(host);
			await mkdir(join(sealed.home, "a"), { recursive: true });
			const a = await host.open(join(sealed.home, "a"), {
				model: SCRIPTED,
				first: STORE,
			});
			const cited = () => HANDLE.exec(toolAnswer(a.file, "spend") ?? "")?.[0];
			await untilAnswered(
				"the conversation cites a handle and ends its turn",
				async () => Boolean(cited()) && turnEnded(a.file),
			).catch((error: unknown) => {
				throw new Error(`${String(error)}\na: ${textOf(a.file)}`);
			});
			const handle = cited() ?? "";
			await host.close(a.sessionId);

			// Where the sealed engine keeps it (support/pi-engine.ts): one
			// key's folder, in the folder every key's lies in.
			const engine = join(sealed.home, ".local", "state");
			const folder = join(engine, "host-engine", a.sessionId);
			const store = join(folder, "durable.sqlite");
			expect(existsSync(store), `its store stood at ${store}`).toBe(true);
			// The pass's own sighting and taking, a fortnight on, held as
			// the host's own list says: its first sighting dates the folder
			// at its last write, which is then a week quiet and more.
			const wroteBefore = host.errors().length;
			const from = {
				engine,
				now: () => Date.now() + 15 * DAY,
				held: async (id: string): Promise<"held" | "unheld"> =>
					(await host.list()).some((one) => one.sessionId === id)
						? "held"
						: "unheld",
			};
			await sightEngineFolders(from);
			const took = await takeEngineFolders(from);
			expect(took, "the pass took the folder the host left").toMatchObject({
				taken: 1,
				odd: 0,
			});
			expect(existsSync(folder), "the folder is gone").toBe(false);

			const again = await host.adopt(a.file);
			expect(again.sessionId).toBe(a.sessionId);
			await steerInbox(sealed, sessionAddress(a.sessionId), `query ${handle}`);
			await untilAnswered(
				"the handle answers on a store made anew, and the turn ends",
				async () =>
					toolAnswer(a.file, "result_query") !== undefined && turnEnded(a.file),
				ROUND_TRIP_MS,
			).catch((error: unknown) => {
				throw new Error(`${String(error)}\na: ${textOf(a.file)}\n${said()}`);
			});
			expect(toolAnswer(a.file, "result_query")).toMatch(/^50 matches\./);
			expect(existsSync(store), "its store, made anew").toBe(true);
			expect(
				host.errors().slice(wroteBefore),
				"what the host wrote since the folder went",
			).not.toMatch(/ENOENT|no such file|unable to open|SQLITE|disk I\/O/i);
		});
	},
	// One host's start, an open, a taking up again and two round trips.
	ROUND_TRIP_MS * 4,
);
