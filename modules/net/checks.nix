# The checks of net, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  passesClippy,
  pkgs,
  ...
}:
{
  # net's tests run as it builds: a real modem's pages and eero's golden
  # record collect into the golden record, the modem first with every
  # channel and its log placed by its own clock, the gateway eero as one
  # device with both its roles and its cable to the modem, a real Sony
  # receiver's answers as eero's device for it with its volume and what
  # it's doing, a real HP printer's pages as eero's device for it with its
  # ink and what it's doing, a source that doesn't answer said so while the
  # rest are kept, and a round before eero has written telling what else
  # answered alone.
  net-reads-the-home-network = pkgs.callPackage ./package.nix { };
  # The made-up house the network page's tests read (site/tests/net.json)
  # is one net would serve, record for record, and what it says of the
  # round before eero has written is what that round tells otherwise
  # (src/serve.rs). Run here and not as net's package builds, by the one
  # test the package leaves unrun, so a change to the page's house alone
  # builds this and no new net (package.nix). The test is asked for by its
  # whole name, so another left unrun for a reason of its own isn't run
  # here. cargo passes where no test has that name, as once it is renamed
  # or cut, so what the tests print is kept and read: unless that one test
  # passed, this fails. It is read once the tests are done rather than in a
  # postCheck, which the hook runs before what it printed is all kept.
  the-network-pages-house-is-one-net-serves =
    let
      test = "serve::tests::the_pages_made_up_house_is_one_net_would_serve";
    in
    (pkgs.callPackage ./package.nix { house = true; }).overrideAttrs {
      pname = "the-network-pages-house-is-one-net-serves";
      checkFlags = [
        "--ignored"
        "--exact"
        test
      ];
      checkPhase = ''
        cargoCheckHook | tee "$NIX_BUILD_TOP/tests-ran"
        if [ "$(grep -cxF "test ${test} ... ok" "$NIX_BUILD_TOP/tests-ran")" != 1 ]; then
          echo "no test named ${test} passed: the house was held to nothing" >&2
          exit 1
        fi
      '';
      installPhase = ''
        touch $out
      '';
    };
  # clippy finds nothing in net, its tests included.
  net-passes-clippy = passesClippy "net-passes-clippy" (pkgs.callPackage ./package.nix { });
}
