# The Biddings' Parts

What `../bidding.rs` keeps apart from itself:

- `kept.rs`: the biddings the node keeps, in a file of its realm's own
  beside the carries, across restarts: one for a change and a person,
  replaced only by one bid later, each standing 30 days, 4096 at the
  most with the one bid longest ago going first; what is bid at this
  node is stamped by it; one the file can't take is refused, what
  stood standing; and each standing as a record of the kind
  `bidding`.
