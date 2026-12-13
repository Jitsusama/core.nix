// Says the made-up fleet (fleet.ts) as JSON, for the map's live test: the
// node's records by kind, the moment they are told at, so the test can
// move every time in them to its own, and how strong a pair is from which
// its line is one of the fleet's heavy. The check that reads the page live
// runs this once as it is built (modules/local-sites/live-checks.nix), so
// the browser's cases and Node's are held to one fleet.

import { stdout } from "node:process";
import { FLEET, fleetTold } from "./fleet.ts";
import { AT } from "./realm.ts";

stdout.write(`${JSON.stringify({ at: AT, strong: FLEET.strong, kinds: fleetTold(AT) })}\n`);
