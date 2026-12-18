# The State Folder's Subvolume

What gives the nodes' state folder a Btrfs subvolume of its own on Linux,
and tells its move every service that writes there, so the move goes only
while none of them runs (`../../subvolumes` holds the move itself).

| File          | What it holds                                              |
| ------------- | ---------------------------------------------------------- |
| `default.nix` | the folder's move, told this module's own writers: the     |
|               | nodes, the balance, the health's count, the hour's runs    |
|               | `../home.nix` names, and every reader the account declares |
| `writers.nix` | how any module names a service of its own to that move, as |
|               | the daemons that say a receptor do beside their units      |
