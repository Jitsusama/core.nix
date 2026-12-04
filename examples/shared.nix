# The example machines more than one check reads, each evaluated once and
# shared, since an evaluation is most of what a check costs: the laptop,
# whose roles and own list between them import every module Linux has
# (laptop.nix), and the Mac, which does the same for a Mac (darwin.nix).
# checks.nix gives both to every folder's checks.
{
  self,
  nixpkgs,
  nix-darwin,
}:
{
  exampleLaptop = import ./laptop.nix {
    core = self;
    inherit nixpkgs;
  };
  exampleMac = import ./darwin.nix {
    core = self;
    inherit nix-darwin;
  };
}
