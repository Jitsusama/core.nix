/**
 * The rates a model is weighed at when it reports none of its own.
 *
 * Claude Code's provider learns its models from Claude Code and takes
 * their prices from pi's Anthropic list, so a model newer than that
 * list comes with every rate zero (`claude-fable-5-2` on 30 December
 * 2026). With no cache read price the trigger can't weigh compacting
 * against carrying the context, and never compacts ahead. Such a model
 * is weighed at its own listed Anthropic rates, else at the newest
 * listed model of its family, the nearest to what its tokens cost.
 */

import type { Api, Model } from "@earendil-works/pi-ai";

/** The provider pi's own list prices Claude's models under. */
const LIST_PROVIDER = "anthropic";

type Rates = Model<Api>["cost"];

interface Catalogue {
	find(provider: string, modelId: string): Model<Api> | undefined;
	getAll(): Model<Api>[];
}

/** A model's own rates where it has a cache read price, else listed ones. */
export function ratesOf(model: Model<Api>, catalogue: Catalogue): Rates {
	if (model.cost.cacheRead > 0) return model.cost;
	const own = catalogue.find(LIST_PROVIDER, model.id);
	if (own && own.cost.cacheRead > 0) return own.cost;
	const family = familyOf(model.id);
	const kin = catalogue
		.getAll()
		.filter(
			(listed) =>
				listed.provider === LIST_PROVIDER &&
				listed.cost.cacheRead > 0 &&
				familyOf(listed.id) === family,
		)
		.sort((a, b) => b.id.localeCompare(a.id, undefined, { numeric: true }))[0];
	return kin?.cost ?? model.cost;
}

/** `claude-fable-5-2` is of `claude-fable`: the name before its version. */
function familyOf(id: string): string {
	return id.replace(/(-\d+)+(\[.*\])?$/u, "");
}
