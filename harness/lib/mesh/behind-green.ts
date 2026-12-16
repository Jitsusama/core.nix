/**
 * The count of machines whose mycelium node is more than an hour
 * behind the newest build any machine runs.
 *
 * A made machine follows the build signed for every machine: a signer
 * builds the node at each checked commit that changes it, and each
 * machine takes that build by itself. So the newest build any ready
 * machine runs is the last one signed, and the moment the first
 * machine took it is when it could be had. A machine is behind when
 * its node is of an older commit, and counted once that moment is more
 * than an hour past: within the hour it is still on its way.
 *
 * What a node says of itself is all this reads: the commit time of the
 * build it runs (`mycelium machines`) and how its take of that build
 * went (`mycelium stood`). So a signer that has stopped shows as no
 * machine behind, however old every node is, which is why the age of
 * the newest build is said beside the count, and what the checked
 * commit reads now where the caller could read it.
 *
 * A machine another made is counted apart from one nobody made: the
 * first follow by themselves, the second move with their owner's
 * update. So the newest build is the newest a made machine runs, where
 * any said: an owner's update can put their machine on a commit no
 * signer has built yet, which puts no follower behind.
 */

/** How long a machine may be behind before it is counted. */
export const WITHIN_MS = 3_600_000;

/** What `mycelium machines` says of one machine, as far as this reads it. */
export interface Machine {
	name: string;
	/** Only a machine saying `ready` is read; the rest are counted as unreached. */
	state: string;
	/** The commit time of the build its node runs, in seconds; absent where its node is too old to say. */
	revision?: number;
	/** The machine that made it, absent for one nobody made. */
	madeBy?: string;
	/** How many sessions it holds. */
	holds?: number;
}

/** What `mycelium stood` says of the build a machine's node runs. */
export interface Stood {
	machine: string;
	commit?: string;
	revision?: number;
	/** When its node took the build. */
	took?: string;
	/** The build it went back from, where a take didn't prove itself. */
	wentBack?: string;
}

/** One machine behind, or one that went back. */
export interface Row {
	machine: string;
	/** The commit its node is built from, where it said. */
	commit?: string;
	/** The commit time of its build, as an ISO time. */
	built?: string;
	/** How many sessions it holds. */
	holds: number;
	made: boolean;
	/** The build it went back from, on a row of those that did. */
	wentBack?: string;
}

/** The count at one moment. */
export interface Behind {
	at: string;
	/** The newest build a ready machine that follows runs; absent where none said. */
	newest?: {
		commit?: string;
		built: string;
		/** When the first machine took it; absent where none on it said. */
		since?: string;
		/** How many ready machines run it. */
		on: number;
	};
	/** Ready machines that said their build. */
	read: number;
	/** Machines behind for more than the hour, oldest build first. */
	behind: Row[];
	/** Machines behind while the newest build is under an hour old. */
	onTheWay: Row[];
	/** Ready machines whose node is too old to say what it runs. */
	unsaid: string[];
	/** Machines whose node took a build and went back from it. */
	wentBack: Row[];
	/** Machines that aren't ready, which nothing here reads. */
	unreached: number;
	/** The checked commit as the caller read it, where it could. */
	green?: string;
}

/** The count, from what each machine's node says of itself. */
export function behindOf(input: {
	machines: readonly Machine[];
	stood: readonly Stood[];
	now: number;
	green?: string;
}): Behind {
	const stood = new Map(input.stood.map((one) => [one.machine, one]));
	const ready = input.machines.filter((one) => one.state === "ready");
	const said = ready.filter((one) => one.revision !== undefined);
	const made = said.filter((one) => one.madeBy !== undefined);
	const follow = made.length > 0 ? made : said;
	const top = Math.max(...follow.map((one) => one.revision ?? 0));
	const onTop = follow.filter((one) => one.revision === top);
	const tooks = onTop
		.map((one) => Date.parse(stood.get(one.name)?.took ?? ""))
		.filter((at) => !Number.isNaN(at));
	const since = tooks.length === 0 ? undefined : Math.min(...tooks);
	const row = (one: Machine): Row => ({
		machine: one.name,
		commit: stood.get(one.name)?.commit,
		built: iso((one.revision ?? 0) * 1000),
		holds: one.holds ?? 0,
		made: one.madeBy !== undefined,
	});
	const older = said
		.filter((one) => (one.revision ?? 0) < top)
		.sort((a, b) => (a.revision ?? 0) - (b.revision ?? 0))

		.map(row);
	// With no machine saying when it took the newest build, its commit
	// time stands in: earlier than the take, so nothing is let off.
	const had = since ?? top * 1000;
	const late = input.now - had > WITHIN_MS;
	return {
		at: iso(input.now),
		newest:
			said.length === 0
				? undefined
				: {
						commit: onTop
							.map((one) => stood.get(one.name)?.commit)
							.find((commit) => commit !== undefined),
						built: iso(top * 1000),
						since: since === undefined ? undefined : iso(since),
						on: onTop.length,
					},
		read: said.length,
		behind: late ? older : [],
		onTheWay: late ? [] : older,
		unsaid: ready
			.filter((one) => one.revision === undefined)
			.map((one) => one.name),
		wentBack: ready.flatMap((one) => {
			const from = stood.get(one.name)?.wentBack;
			return from === undefined ? [] : [{ ...row(one), wentBack: from }];
		}),
		unreached: input.machines.length - ready.length,
		green: input.green,
	};
}

function iso(at: number): string {
	return new Date(at).toISOString().replace(/\.\d+Z$/, "Z");
}

function short(commit: string | undefined): string {
	return commit === undefined ? "a commit unsaid" : commit.slice(0, 12);
}

function minutes(from: string, to: string): number {
	return Math.round((Date.parse(to) - Date.parse(from)) / 60_000);
}

function table(rows: readonly Row[]): string[] {
	return [
		"| Machine | Its node's commit | Built | Sessions |",
		"| --- | --- | --- | ---: |",
		...rows.map(
			(one) =>
				`| ${one.machine} | ${short(one.commit)} | ${one.built ?? ""} | ${one.holds} |`,
		),
	];
}

/** The count as a section of a report. */
export function renderBehind(count: Behind): string {
	const lines = ["# Nodes Behind Green", ""];
	const newest = count.newest;
	if (newest === undefined) {
		lines.push(
			`No ready machine said what its node runs at ${count.at}; ${count.unreached} weren't ready.`,
			"",
		);
		return lines.join("\n");
	}
	const made = count.behind.filter((one) => one.made);
	const own = count.behind.filter((one) => !one.made);
	lines.push(
		`Machines another made whose node is more than an hour behind: **${made.length === 0 ? "none" : made.length}** of ${count.read} that said, at ${count.at}.`,
		"",
	);
	const age =
		newest.since === undefined
			? `no machine on it said when it took it; it was committed ${newest.built}`
			: `first taken ${newest.since}, ${minutes(newest.since, count.at)} minutes before`;
	lines.push(
		`The newest build is of ${short(newest.commit)}, on ${newest.on}: ${age}.`,
	);
	if (count.green !== undefined) {
		lines.push(
			newest.commit === undefined
				? `Green reads ${short(count.green)}.`
				: count.green === newest.commit
					? "Green reads the same commit."
					: `Green reads ${short(count.green)}: a later commit, signed only if it changes the node.`,
		);
	}
	lines.push("");
	if (made.length > 0) {
		lines.push(...table(made), "");
	}
	if (own.length > 0) {
		lines.push(
			`Machines nobody made, which move with their owner's update: ${own.length} behind.`,
			"",
			...table(own),
			"",
		);
	}
	if (count.onTheWay.length > 0) {
		lines.push(
			`Still on the way inside the hour: ${count.onTheWay.map((one) => one.machine).join(", ")}.`,
			"",
		);
	}
	for (const one of count.wentBack) {
		lines.push(
			`${one.machine} took a build and went back from it: ${one.wentBack}.`,
			"",
		);
	}
	if (count.unsaid.length > 0) {
		lines.push(`Too old to say what they run: ${count.unsaid.join(", ")}.`, "");
	}
	if (count.unreached > 0) {
		lines.push(`Not ready, so not read: ${count.unreached}.`, "");
	}
	return lines.join("\n");
}
