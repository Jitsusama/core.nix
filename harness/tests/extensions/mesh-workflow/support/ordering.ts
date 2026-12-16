/**
 * What the ordered carry's tests share: an order as a node's steer
 * gives it, and an idle session holding nothing that keeps what its
 * carry did, refused and noted.
 */

import {
	createOrderedCarrying,
	type OrderedCarryHost,
} from "../../../../extensions/mesh-workflow/ordered-carry.ts";

/** An order to carry the session to another machine. */
export const ORDER = {
	to: "skiff",
	why: "its camera work needs the Mac",
	by: "WCJQSG",
};

/** An idle session holding nothing, with what each test changes. */
export function session(over: Partial<OrderedCarryHost> = {}) {
	const did: string[] = [];
	const refused: string[] = [];
	const noted: string[] = [];
	const ordering = createOrderedCarrying({
		session: () => "s-ordered",
		idle: () => true,
		abort: () => did.push("abort"),
		holds: async () => undefined,
		hold: () => ({ release: () => undefined, carried: () => undefined }),
		carry: async ({ to }) => {
			did.push(`carry to ${to}`);
		},
		refuse: async (why) => {
			refused.push(why);
		},
		tell: () => undefined,
		close: (by) => did.push(`close: ${by}`),
		carryOn: () => undefined,
		stopping: () => [],
		note: (text) => {
			did.push("note");
			noted.push(text);
		},
		...over,
	});
	return { ordering, did, refused, noted };
}
