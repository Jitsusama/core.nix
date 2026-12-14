// The made-up fleet (fleet.ts) as the page reads it: each kind's records
// told whole to a watch of its own and read at the realm's own hour, with
// what its cases ask of it by name. It is apart from fleet.ts, which
// tell-fleet.ts says with only this folder at hand, since reading takes the
// page's own model and the kit's records.

import { Held } from "../../../local-sites/kit/records.ts";
import { nowOf } from "../model.ts";
import { FLEET, fleetAddress, fleetTold } from "./fleet.ts";
import { AT, type Realm } from "./realm.ts";

/** The fleet as a realm: its reading, the keys on the first cell that needs him. */
function fleet(): Realm {
  const told = fleetTold();
  const held = (kind: string): Held => {
    const watch = new Held();
    watch.took({ records: told[kind] ?? [] });
    return watch;
  };
  const now = nowOf(
    {
      cell: held("cell"),
      machine: held("machine"),
      builder: held("builder"),
      tie: held("tie"),
      fed: held("fed"),
      forage: held("forage"),
      network: held("network"),
    },
    AT,
  );
  return {
    now,
    cursor: fleetAddress(FLEET.needs[0]),
    asks: FLEET.needs.map(fleetAddress),
    stuck: [],
  };
}

export { fleet };
