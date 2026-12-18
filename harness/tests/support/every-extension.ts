/**
 * Load every extension of the package as pi does, into one process,
 * and say what that did to the process's listeners.
 *
 * The entry script of a child node of its own (see
 * tests/package/hosted-loads-add-no-process-listeners.test.ts), since a
 * listener once added stays for the life of the process and a
 * once-per-process marker another test set would hide one. Importing
 * it runs it: hosted when EVERY_EXTENSION is `hosted`, and its report
 * is the last line it prints, after `LOADED `. Each
 * extension is loaded through jiti with its module cache off, as pi's
 * loader does, so each conversation gets its own module instances; its
 * factory runs and its `session_start` handlers fire inside that
 * conversation. pi is faked: what an extension registers is kept, and
 * anything else it calls answers nothing. The report also names the
 * tools so registered that a session declares as it starts, and the
 * places in the package that asked which folder the process stands in
 * while an extension's modules were evaluated, before its factory was
 * called.
 */

import { readdirSync, realpathSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import type { ToolLoadout } from "@earendil-works/pi-coding-agent";
import { installHost, withSession } from "../../lib/core/session/index.ts";
import { stoodIn as stoodInAtFirst } from "../package/asks-the-folder.ts";
import { type FakePi, fakePi } from "./fake-pi.ts";
import { sessionHost } from "./session-host.ts";

/** What loading every extension did, for the parent to judge. */
export interface Loaded {
	/** How many extensions loaded. */
	readonly extensions: number;
	/** Listeners each process event gained, by event name. */
	readonly added: Record<string, number>;
	/** An extension whose load or start threw, with what it said. */
	readonly failed: readonly string[];
	/**
	 * The tools a session declares as it starts, by name: those
	 * registering activates, less any a tool's loadout hides.
	 */
	readonly declared: readonly string[];
	/**
	 * The places in the package that asked the process which folder it
	 * stands in while an extension's modules were evaluated, before its
	 * factory ran: a file and line, and the file that reached it.
	 */
	readonly stoodIn: readonly string[];
	/**
	 * Whether a module that asks so as it loads, behind an import and
	 * loaded once already by this file, was seen asking.
	 */
	readonly stoodInSeen: boolean;
}

const ROOT = join(import.meta.dirname, "..", "..");

/** Where a host pins the pi its conversations' subagents run, before any load. */
const STARTUP_INSTALL_KEY = Symbol.for("pi.subagent.startupPiInstall");

/** pi's own rewrite of typebox's old name, which its loader applies. */
const ALIAS = {
	"@sinclair/typebox/value": "typebox/value",
	"@sinclair/typebox/compile": "typebox/compile",
	"@sinclair/typebox": "typebox",
};

/** Every extension pi finds under `./extensions`: a folder with an index.ts. */
function extensionEntries(): string[] {
	const dir = join(ROOT, "extensions");
	return readdirSync(dir)
		.map((name) => join(dir, name, "index.ts"))
		.filter((entry) => {
			try {
				return statSync(entry).isFile();
			} catch {
				// A folder with no entry is not an extension pi loads.
				return false;
			}
		})
		.sort();
}

/** A module that asks which folder the process stands in as it loads. */
const ASKS_AS_IT_LOADS = join(ROOT, "tests", "package", "asks-the-folder.ts");

/** The module the fixture's ask is made in, behind the one imported. */
const ASKS_BEHIND = "tests/package/asks-the-folder-behind.ts";

/** This file, from the package's folder: its frames are no module's. */
const THIS = "tests/support/every-extension.ts";

/** The frame of {@link importing} on a stack, by the function's name. */
const IMPORTING = /^\s*at (?:async )?importing \(/u;

/** A frame of node's own code or of none: path.resolve asks too. */
const NO_MODULES = /\bnode:[\w/.-]+:\d+:\d+\)?$|\(<anonymous>\)$|\(native\)$/u;

/** How a frame ends: the line and column of its place in a file. */
const LINE_AND_COLUMN = /:(\d+):\d+\)?$/u;

/**
 * The file and line of a stack's frame, from the package's folder,
 * where the frame is the package's own code and no dependency's.
 */
function ownPlace(frame: string): string | undefined {
	const at = frame.indexOf(`${ROOT}/`);
	if (at < 0) return undefined;
	const place = frame.slice(at + ROOT.length + 1);
	if (place.includes("node_modules")) return undefined;
	return place.replace(LINE_AND_COLUMN, ":$1");
}

/**
 * Where in the package the call with this stack was made while a module
 * was being evaluated, or nothing where it wasn't or a dependency made
 * it. The stack of such a call passes through {@link importing}, where
 * a timer an earlier extension left running, whose stack begins at the
 * timer, asks of a folder long known. The place is of the code that
 * called, past node's own functions, with the next file of the package
 * on the stack: a helper asks when a module calls it as it loads, and
 * the module is the one to mend. A dependency's own ask is left out,
 * since the loader's and the compiler's are among them and are no
 * module's of the package. The place is answered first and what there
 * is to say of it second, since many modules reach one that asks.
 */
function askedAsItLoaded(stack: string): [string, string] | undefined {
	const frames = stack.split("\n").slice(1);
	const load = frames.findIndex((frame) => IMPORTING.test(frame));
	if (load < 0) return undefined;
	const places = frames
		.slice(0, load)
		.filter((frame) => !NO_MODULES.test(frame))
		.map(ownPlace)
		.filter((place) => !place?.startsWith(`${THIS}:`));
	const [asker] = places;
	if (asker === undefined) return undefined;
	const file = asker.slice(0, asker.lastIndexOf(":"));
	const reached = places.find(
		(place) => place !== undefined && !place.startsWith(`${file}:`),
	);
	return [
		asker,
		reached === undefined ? asker : `${asker}, reached from ${reached}`,
	];
}

/**
 * Runs `load`, which imports modules and calls nothing they export, and
 * adds to `asked` each place in the package that asked the process
 * which folder it stands in meanwhile ({@link askedAsItLoaded}), by
 * the place, with the first module seen to reach it. pi may
 * import a keyed package's modules before it knows the folder a session
 * works in (a start held at its launcher's go, which core.nix's
 * modules/pi/windowed-pi builds into pi), so a module that reads the
 * folder as it loads would read its launcher's. Only an ask made while
 * a module is evaluated is counted: one a module starts as it loads and
 * makes a tick later, off a timer or a promise, is not.
 */
async function importing<T>(
	asked: Map<string, string>,
	load: () => Promise<T>,
): Promise<T> {
	const cwd = process.cwd;
	const frames = Error.stackTraceLimit;
	// A module many imports deep asks from far below this file's frame.
	Error.stackTraceLimit = Number.POSITIVE_INFINITY;
	process.cwd = () => {
		const place = askedAsItLoaded(new Error("asked").stack ?? "");
		if (place !== undefined && !asked.has(place[0])) asked.set(...place);
		return cwd.call(process);
	};
	try {
		return await load();
	} finally {
		process.cwd = cwd;
		Error.stackTraceLimit = frames;
	}
}

/** The listener count of every event the process has listeners for. */
function listeners(): Map<string, number> {
	return new Map(
		process
			.eventNames()
			.map((name) => [String(name), process.listenerCount(name)] as const),
	);
}

/** Answers anything asked of it with nothing, so a call never throws. */
function nothing(): unknown {
	const answer: unknown = new Proxy(() => undefined, {
		get: (_target, key) => (key === "then" ? undefined : answer),
		apply: () => undefined,
	});
	return answer;
}

/**
 * The package's fake pi for one runtime, where a member it leaves out
 * answers nothing rather than throwing: sixty extensions reach for more
 * of pi than any one test does, and only what they add to the process
 * is asked here.
 */
function lenientPi(): FakePi {
	const pi = fakePi({
		getFlag: () => undefined,
		getActiveTools: () => [],
		getAllTools: () => [],
		getCommands: () => [],
		getMcpServers: () => [],
		getThinkingLevel: () => "off",
	});
	return new Proxy(pi, {
		get: (target, key, receiver) =>
			key in target ? Reflect.get(target, key, receiver) : () => undefined,
	});
}

/** The exposures pi activates a tool for as it is registered. */
const ACTIVE_WHEN_REGISTERED = new Set(["direct", "model-only"]);

/**
 * The tools pi declares to the model as a session starts, of those an
 * extension registered: each whose exposure registering activates,
 * less those a tool's `prepareLoadout` hides. The loadout a hook is
 * handed answers nothing, since the hooks here hide by name alone.
 */
function declaredAtStart(tools: FakePi["recorded"]["tools"]): string[] {
	const active = tools.filter(
		(tool) =>
			ACTIVE_WHEN_REGISTERED.has(tool.exposure ?? "direct") &&
			tool.defaultActive !== false,
	);
	const hidden = new Set(
		active.flatMap(
			(tool) =>
				tool.prepareLoadout?.(nothing() as ToolLoadout)?.hiddenDeclarations ??
				[],
		),
	);
	return [...new Set(active.map((tool) => tool.name))]
		.filter((name) => !hidden.has(name))
		.sort();
}

/** The context a conversation's hooks get, for conversation `id`. */
function contextFor(id: string, cwd: string): unknown {
	const known: Record<string, unknown> = {
		cwd,
		hasUI: false,
		isIdle: () => true,
		hasPendingMessages: () => false,
		signal: undefined,
		model: undefined,
		sessionManager: {
			getSessionId: () => id,
			getSessionFile: () => undefined,
			getCwd: () => cwd,
			getEntries: () => [],
			getBranch: () => [],
			getHeader: () => undefined,
		},
		ui: nothing(),
	};
	return new Proxy(known, {
		get: (target, key) =>
			typeof key === "string" && key in target ? target[key] : nothing(),
	});
}

/**
 * Load and start every extension for conversations a and b under an
 * installed host when `hosted`, or for one conversation on plain pi.
 */
async function loadEveryExtension(hosted: boolean): Promise<Loaded> {
	// pi's real folder, where pnpm keeps the jiti it loads extensions with.
	const piDir = realpathSync(
		join(ROOT, "node_modules", "@earendil-works", "pi-coding-agent"),
	);
	const { createJiti } = createRequire(join(piDir, "package.json"))("jiti");
	const jiti = createJiti(import.meta.url, {
		moduleCache: false,
		alias: ALIAS,
	});
	const entries = extensionEntries();
	const conversations = hosted ? ["a", "b"] : ["plain"];
	if (hosted) {
		(globalThis as Record<symbol, unknown>)[STARTUP_INSTALL_KEY] = {
			node: process.execPath,
			entry: join(piDir, "dist", "bundle", "cli.js"),
		};
		installHost(sessionHost({ pid: process.pid, startedAt: Date.now() }).host);
	}
	// A host has pi loaded before any extension, and pi's own lockfile
	// library hooks every signal once per process as it loads: that is
	// pi's, so it is counted before the extensions are.
	await import("@earendil-works/pi-coding-agent");
	const before = listeners();
	const stoodIn = new Map<string, string>();
	const seen = new Map<string, string>();
	const failed: string[] = [];
	try {
		await importing(seen, () => jiti.import(ASKS_AS_IT_LOADS));
	} catch (error) {
		failed.push(`asks-the-folder (load): ${String(error)}`);
	}
	const tools: FakePi["recorded"]["tools"] = [];
	for (const id of conversations) {
		const pi = lenientPi();
		const { handlers } = pi.recorded;
		for (const entry of entries) {
			const name = entry.split("/").at(-2) ?? entry;
			try {
				// The host loads a conversation's extensions inside it.
				await withSession(id, async () => {
					const factory = await importing<(pi: FakePi) => unknown>(
						stoodIn,
						() => jiti.import(entry, { default: true }),
					);
					await factory(pi);
				});
			} catch (error) {
				failed.push(`${name} (load): ${String(error)}`);
			}
		}
		const ctx = contextFor(id, process.cwd());
		for (const handler of handlers.get("session_start") ?? []) {
			try {
				await withSession(id, () =>
					handler({ type: "session_start", reason: "startup" }, ctx),
				);
			} catch (error) {
				failed.push(`session_start: ${String(error)}`);
			}
		}
		tools.push(...pi.recorded.tools);
	}
	const after = listeners();
	const added: Record<string, number> = {};
	for (const [name, count] of after) {
		const grown = count - (before.get(name) ?? 0);
		if (grown > 0) added[name] = grown;
	}
	return {
		extensions: entries.length,
		added,
		failed,
		declared: declaredAtStart(tools),
		stoodIn: [...stoodIn.values()].sort(),
		// This file's own import loaded the fixture first, as it loaded
		// the modules every extension shares: a load that took those from
		// a cache would see neither ask.
		stoodInSeen:
			stoodInAtFirst === process.cwd() &&
			[...seen.keys()].some((place) => place.startsWith(`${ASKS_BEHIND}:`)),
	};
}

const loaded = await loadEveryExtension(
	process.env.EVERY_EXTENSION === "hosted",
);
// biome-ignore lint/suspicious/noConsole: the parent test reads this child's report from its output.
console.log(`LOADED ${JSON.stringify(loaded)}`);
// Extensions leave timers running; what they added is already said.
process.exit(0);
