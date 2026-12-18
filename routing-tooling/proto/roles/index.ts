/**
 * A prototype, for the routing round's seam tests: kinds of work named
 * as models.
 *
 * Each role of a fixed vocabulary is registered as a virtual model
 * `role/<name>`, so every door that already carries a model carries a
 * role: `pi --model role/find`, the sprout wire's `model`, hypha
 * inoculate's `model`, a fleet job's and a roster's. The machine's own
 * table says what each role runs on here, as an ordered list of
 * `provider/id:level`; the first whose provider has credentials on this
 * machine is taken, and a role the table leaves out, or whose every
 * candidate is missing, takes the table's `default`.
 *
 * A session started on a role is moved onto the physical model and
 * level once, as it starts and before its first request, so everything
 * after reads a plain model: its prices, its window, its cache. The
 * role is kept in the session's log as a `role` entry, for spend to be
 * counted by. `route()` answers the same pair for any request that
 * still reaches the virtual model, and keeps a session where its last
 * answer came from, so a table changed under a live session rewrites no
 * cache.
 *
 * The table is read from the file `PI_ROLES_TABLE` names. With
 * `PI_ROLES_KEEP_VIRTUAL=1` the session is left on the virtual model,
 * to see what the harness makes of one.
 */

import { readFileSync } from "node:fs";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";

/** The kinds of work a start may name. */
const ROLES = [
	"build",
	"find",
	"lead",
	"config",
	"digest",
	"report",
	"list",
	"quick",
] as const;

const LEVELS = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

interface Table {
	readonly default?: string;
	readonly roles?: Readonly<Record<string, readonly string[]>>;
}

interface Chosen {
	readonly provider: string;
	readonly id: string;
	readonly level: string | undefined;
	/** Which candidate of the role's list it was, from zero; -1 for the default. */
	readonly rank: number;
}

function table(): Table {
	const path = process.env.PI_ROLES_TABLE;
	if (!path) return {};
	return JSON.parse(readFileSync(path, "utf8")) as Table;
}

/** `provider/id[:level]` split at the first slash and the last colon. */
function named(word: string): Omit<Chosen, "rank"> | undefined {
	const slash = word.indexOf("/");
	if (slash <= 0) return undefined;
	const colon = word.lastIndexOf(":");
	const levelled = colon > slash && LEVELS.includes(word.slice(colon + 1));
	return {
		provider: word.slice(0, slash),
		id: word.slice(slash + 1, levelled ? colon : undefined),
		level: levelled ? word.slice(colon + 1) : undefined,
	};
}

/** What `role` runs on here: its first candidate this machine can ask. */
function chosenFor(role: string, ctx: ExtensionContext): Chosen | undefined {
	const read = table();
	const available = ctx.modelRegistry.getAvailable();
	const has = (one: { provider: string; id: string }) =>
		available.some(
			(model) => model.provider === one.provider && model.id === one.id,
		);
	const candidates = read.roles?.[role] ?? [];
	for (const [rank, word] of candidates.entries()) {
		const one = named(word);
		if (one && has(one)) return { ...one, rank };
	}
	const fallback = read.default ? named(read.default) : undefined;
	return fallback && has(fallback) ? { ...fallback, rank: -1 } : undefined;
}

export default function roles(pi: ExtensionAPI) {
	for (const role of ROLES) {
		pi.registerVirtualModel({
			provider: "role",
			id: role,
			name: `Role: ${role}`,
			thinkingLevels: LEVELS,
			route(request, ctx) {
				// Where the session last answered from, so no cache is rewritten.
				const sticky = request.failed ?? request.previous;
				if (sticky) {
					return {
						model: sticky.model,
						thinkingLevel: sticky.thinkingLevel ?? "medium",
					};
				}
				const chosen = chosenFor(role, ctx);
				const model = chosen
					? ctx.modelRegistry.find(chosen.provider, chosen.id)
					: undefined;
				if (!chosen || !model) {
					throw new Error(`role/${role} resolves to no model on this machine`);
				}
				return { model, thinkingLevel: chosen.level ?? "high" };
			},
		});
	}

	pi.on("session_start", async (event, ctx) => {
		const selected = ctx.model;
		if (selected?.provider !== "role") return;
		const role = selected.id;
		const chosen = chosenFor(role, ctx);
		const said = {
			role,
			reason: event.reason,
			selectedCost: selected.cost,
			selectedWindow: selected.contextWindow,
			chosen: chosen ?? null,
			kept: process.env.PI_ROLES_KEEP_VIRTUAL === "1",
		};
		if (!chosen) {
			pi.appendEntry("role", { ...said, error: "no model on this machine" });
			return;
		}
		if (said.kept) {
			pi.appendEntry("role", said);
			return;
		}
		const model = ctx.modelRegistry.find(chosen.provider, chosen.id);
		const moved = model ? await pi.setModel(model) : false;
		// A level the start itself named (role/find:low) is the caller's word;
		// the table's stands where it named none. The prototype can't tell the
		// two apart from pi's default, so the table's wins here.
		if (moved && chosen.level) pi.setThinkingLevel(chosen.level as never);
		pi.appendEntry("role", { ...said, moved });
	});
}
