/**
 * How a change host's token was asked for and handed on before a
 * machine's config could say (`../workplace/change-host-token.ts`),
 * for a machine whose config says nothing of it yet.
 *
 * A harness reaches a machine apart from its config: a cloud machine
 * made before the key keeps the config it was made with and takes each
 * new harness as it is laid. So a harness that asked only as a config
 * tells would, on such a machine, hand its fenced commands no token,
 * and none of them could read a change or push a branch until the
 * machine was made again. This is what every machine ran until then,
 * read only where the config is silent: a config that tells the key is
 * the whole of what is asked and handed, and one that can't be read
 * asks nothing.
 *
 * This file goes once every machine that names a change host tells how
 * its token is asked, and nothing is added to it.
 */

import type { HostTokenTold } from "../workplace/change-host-token.ts";

/** What was asked and handed before a config could say. */
export const HOST_TOKEN_BEFORE: HostTokenTold = {
	command: ["mint", "token"],
	fresh: "--fresh",
	variables: { token: "WGH_TOKEN", host: "WGH_HOST" },
};
