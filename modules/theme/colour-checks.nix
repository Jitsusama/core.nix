# The checks of what the theme's colours and numbers are held to, which
# theme's checks.nix gathers beside its own, kept apart since they change
# with colour.nix, shared.nix and the picture behind the desktop alone.
{
  account,
  bareNixos,
  holds,
  lib,
  pkgs,
  self,
  workstation,
  ...
}:
{
  # A theme that draws text too faint to read doesn't build, by WCAG's ratio
  # or by APCA's lightness contrast. WCAG's black on white is 21:1, and
  # #777777 on white just misses 4.5:1; Osaka Jade's own muted, at 2.90:1, is
  # the faint text it was made to catch. APCA's black on white is Lc 106.0
  # and white on black 107.9, its own reference values; Osaka Jade's old
  # text, parchment, passes 4.5:1 yet is Lc 67.6, too dim for body text. A
  # terminal's page clear by a tenth draws Osaka Jade's words at Lc 74.9 over
  # a picture that gets as light as white, where 0.92 keeps 76.0; over the
  # lightest its own woods get, the 0.88 it ships with keeps 75.6 and 0.86
  # falls to 74.7; and with no picture it clears nothing and is refused
  # nothing. Dark words on a light page are dimmed by the picture's darkest
  # and not by its lightest, and a page more than whole is refused by name.
  # The page another machine is drawn on is lighter by its tint: given the
  # terminal's own words rather than the lighter ones it ships with, they
  # read on it whole and are Lc 73.2 through it over the woods' lightest;
  # given Osaka Jade's faint muted, they're refused on it whole, at 2.60:1.
  # What a theme says of its picture is for that picture alone: a machine
  # that names a picture of its own is held over white and black and clears
  # by 0.92, not Osaka Jade's 0.88, so it builds; saying 0.88 itself, its
  # words read Lc 73.8 over white and the other machine's 73.1; and it's
  # held over that picture's own ends once it says them. Under a theme whose
  # page is more whole than 0.92 it keeps the theme's, 0.96 here. A theme
  # file that names a picture and neither end of it is held over white too.
  a-faint-theme-is-refused =
    let
      contrast = import ./contrast.nix { inherit lib; };
      apca = import ./apca.nix { inherit lib; };
      homeOf =
        theme:
        account (bareNixos [
          {
            home-manager.users.someone = {
              imports = [ ./home.nix ];
              jitsusama.theme = theme;
            };
          }
        ]);
      refusals = home: map (check: check.message) (lib.filter (check: !check.assertion) home.assertions);
      refusedOf = theme: refusals (homeOf theme);
      refused = colours: refusedOf { inherit colours; };
      tooClear = refusedOf {
        window.opacity = "0.9";
        wallpaper.lightest = "#ffffff";
      };
      tooClearOverWoods = refusedOf { window.opacity = "0.86"; };
      clearOverNothing = refusedOf {
        window.opacity = "0.9";
        wallpaper.desktop = null;
      };
      clearAndLight = refusedOf {
        window.opacity = "0.5";
        terminal = {
          background = "#ffffff";
          foreground = "#000000";
        };
      };
      tooWhole = refusedOf { window.opacity = "1.5"; };
      anotherPicture = homeOf { wallpaper.desktop = "/a/picture/of/its/own.png"; };
      anotherPictureClearer = refusedOf {
        wallpaper.desktop = "/a/picture/of/its/own.png";
        window.opacity = "0.88";
      };
      # Osaka Jade with its picture named and neither end of it said.
      noEnds = refusedOf {
        file = builtins.toFile "a-picture-and-no-ends.toml" (
          lib.replaceStrings [ "lightest = \"#dcc58a\"\n" "darkest = \"#090f0d\"\n" ] [ "" "" ] (
            builtins.readFile ./osaka-jade.toml
          )
        );
      };
      # Another picture under a theme whose page is more whole than 0.92.
      wholerOverAnother = homeOf {
        wallpaper.desktop = "/a/picture/of/its/own.png";
        file = builtins.toFile "a-page-more-whole.toml" (
          lib.replaceStrings [ "opacity = \"0.88\"" ] [ "opacity = \"0.96\"" ] (
            builtins.readFile ./osaka-jade.toml
          )
        );
      };
      anotherPictureSaid = refusedOf {
        window.opacity = "0.88";
        wallpaper = {
          desktop = "/a/picture/of/its/own.png";
          lightest = "#dcc58a";
          darkest = "#090f0d";
        };
      };
      # Words that pass 4.5:1 on the page and are Lc 67.6 there are held
      # through a page that clears, and aren't through one that's whole.
      clearAndDim = refusedOf { terminal.foreground = "#C1C497"; };
      wholeAndDim = refusedOf {
        window.opacity = "1";
        terminal.foreground = "#C1C497";
      };
      # The page another machine is drawn on, with the terminal's own words.
      dimElsewhere = refusedOf { elsewhere.foreground = "#D6D5BC"; };
      faintElsewhere = refusedOf { elsewhere.foreground = "#53685B"; };
      away = "elsewhere foreground on another machine's page";
      words = "terminal foreground on a page letting the picture's";
      faint = refused { muted = "#53685B"; };
      dim = refused { text = "#C1C497"; };
      faintMark = refused { person = "#D2689C"; };
      # Reads on the ground but not on a selected row, as floating surfaces
      # draw one.
      faintSelected = refused { person = "#D77AA8"; };
      # A warning's and an alert's marks are held as every mark is, Osaka
      # Jade's old red among them, so a problem never reads fainter than
      # the rows around it.
      faintAlert = refused { alert = "#FF5345"; };
      faintWarning = refused { warning = "#FF5345"; };
    in
    holds "a-faint-theme-is-refused" "A faint theme wasn't refused, or one that reads was." (
      contrast.show (contrast.ratio "#000000" "#ffffff") == "21.00"
      && contrast.show (contrast.ratio "#777777" "#ffffff") == "4.47"
      && lib.any (lib.hasInfix "muted on background: 2.90:1") faint
      && apca.show (apca.lc "#000000" "#ffffff") == "106.0"
      && apca.show (apca.lc "#ffffff" "#000000") == "107.9"
      && apca.lc "#ffffff" "#000000" < 0
      && lib.any (lib.hasInfix "text on background: Lc 67.6, under 75") dim
      && lib.any (lib.hasInfix "person on background: Lc 39.5, under 45") faintMark
      && lib.any (lib.hasInfix "person on a selected row: Lc 42.1, under 45") faintSelected
      && !lib.any (lib.hasInfix "person on background") faintSelected
      && lib.any (lib.hasInfix "alert on background: Lc 42.5, under 45") faintAlert
      && lib.any (lib.hasInfix "alert on a selected row: Lc 39.2, under 45") faintAlert
      && lib.any (lib.hasInfix "warning on a selected row: Lc 39.2, under 45") faintWarning
      && lib.any (lib.hasInfix "${words} lightest (#ffffff) through: Lc 74.9, under 75") tooClear
      && !lib.any (lib.hasInfix "${words} darkest") tooClear
      && lib.any (lib.hasInfix "says, 0.9 here: nearer 1 it clears less") tooClear
      && lib.any (lib.hasInfix "${words} lightest (#dcc58a) through: Lc 74.7, under 75") tooClearOverWoods
      && !lib.any (lib.hasInfix "nearer 1") dim
      && lib.any (lib.hasInfix "${words} lightest (#dcc58a) through") clearAndDim
      && wholeAndDim == [ ]
      && clearOverNothing == [ ]
      && lib.any (lib.hasInfix "${words} darkest (#090f0d) through") clearAndLight
      && !lib.any (lib.hasInfix "${words} lightest") clearAndLight
      && lib.any (lib.hasInfix "${away} letting the picture's lightest (#dcc58a) through: Lc 73.2, under 75") dimElsewhere
      && !lib.any (lib.hasInfix "${away}:") dimElsewhere
      && lib.any (lib.hasInfix "${away}: 2.60:1") faintElsewhere
      && refusals anotherPicture == [ ]
      && anotherPicture.jitsusama.theme.window.opacity == "0.92"
      && anotherPicture.jitsusama.theme.wallpaper.lightest == "#ffffff"
      && anotherPicture.jitsusama.theme.wallpaper.darkest == "#000000"
      && lib.any (lib.hasInfix "${words} lightest (#ffffff) through: Lc 73.8, under 75") anotherPictureClearer
      && lib.any (lib.hasInfix "${away} letting the picture's lightest (#ffffff) through: Lc 73.1") anotherPictureClearer
      && !lib.any (lib.hasInfix "#dcc58a") anotherPictureClearer
      && lib.any (lib.hasInfix "${words} lightest (#ffffff) through: Lc 73.8, under 75") noEnds
      && !lib.any (lib.hasInfix "#dcc58a") noEnds
      && wholerOverAnother.jitsusama.theme.window.opacity == "0.96"
      && refusals wholerOverAnother == [ ]
      && anotherPictureSaid == [ ]
      && lib.any (lib.hasInfix "window.opacity is 1.5: a page is whole at 1") tooWhole
      && !lib.any (lib.hasInfix "letting") tooWhole
      && refused { } == [ ]
    );

  # The picture behind the desktop holds nothing lighter or darker, in red,
  # green or blue, than the theme says it does. A terminal's words are held
  # through its page over those two colours (colour.nix), which holds them
  # over every part of the picture only while that's so. It's read for the
  # theme core's machines draw by default, at core's own lock of the
  # wallpapers: the one theme here that names a picture.
  the-picture-is-within-its-ends =
    let
      check = "the-picture-is-within-its-ends";
      inherit ((account workstation).jitsusama.theme) wallpaper;
      picture =
        if lib.hasPrefix "/" wallpaper.desktop then
          wallpaper.desktop
        else
          "${self.inputs.wallpapers}/${wallpaper.desktop}";
    in
    if wallpaper.desktop == null then
      holds check "" true
    else
      pkgs.runCommandLocal check { nativeBuildInputs = [ pkgs.imagemagick ]; } ''
        $BASH ${./the-picture-is-within-its-ends.sh} \
          ${lib.escapeShellArgs [
            picture
            wallpaper.desktop
            wallpaper.lightest
            wallpaper.darkest
          ]}
        touch $out
      '';

  # The check above can refuse: a picture one level past either end, in
  # red, in green or in blue, is refused by that end's name and no other,
  # one at both ends passes, one kept in greys is read as the colours it
  # shows, and a measurement that isn't six levels from 0 to 255 is refused
  # rather than read as none.
  a-picture-past-its-ends-is-refused =
    pkgs.runCommandLocal "a-picture-past-its-ends-is-refused"
      { nativeBuildInputs = [ pkgs.imagemagick ]; }
      ''
        $BASH ${./a-picture-past-its-ends-is-refused.sh} ${./the-picture-is-within-its-ends.sh}
        touch $out
      '';

  # A number the theme gives is one JSON reads, which is how every number
  # of it is read: a whole part with no zero leading it, then at most one
  # point with digits after. One under zero JSON reads too, and it's
  # refused all the same, since nothing the theme counts goes under zero.
  a-number-is-one-json-reads =
    let
      inherit
        (import ./shared.nix {
          inherit lib;
          cfg.file = ./osaka-jade.toml;
        })
        number
        ;
      read = [
        "0"
        "0.92"
        "1"
        "12"
        "10.5"
        "1.05"
      ];
      unread = [
        "00"
        "00.92"
        "012"
        "01.5"
        ".5"
        "1."
        "1.5.2"
        ""
      ];
      counts = one: builtins.isInt one || builtins.isFloat one;
    in
    holds "a-number-is-one-json-reads" "A number JSON can't read was taken, or one it reads refused." (
      lib.all number.check read
      && lib.all (one: counts (builtins.fromJSON one)) read
      && !lib.any number.check unread
      && counts (builtins.fromJSON "-1")
      && !number.check "-1"
    );
}
