# The look every program Joel sees shares, read from one theme file beside
# this module (docs/design.md says what a theme holds and why). A program's
# module reads it from jitsusama.theme and writes it in the program's own
# format, so a terminal, a notification and the lock screen all look alike,
# and picking another theme changes them all. Surfaces name what a colour
# means (its colours), never the colour itself, and the theme is checked for
# legibility as the machine is evaluated.
#
# Its colours, type and space are modules of their own beside it, by the
# design's sections (colour.nix, type.nix, space.nix); this one holds the rest
# and writes the theme out for programs that read it whole.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.theme;
  inherit (import ./shared.nix { inherit lib cfg; }) theme given number;
  behind = import ./behind.nix;

  # Whether the desktop's picture is the theme's own. What a theme says of
  # its picture goes for that picture alone: how light and how dark it
  # gets, and how far a page may clear over it.
  ownPicture = cfg.wallpaper.desktop == given "wallpaper" "desktop" null;

  themes = {
    osaka-jade = ./osaka-jade.toml;
    flexoki-light = ./flexoki-light.toml;
  };

  # The marks every surface draws from, looked up by meaning, each with a
  # stand-in a console font can draw (glyphs.nix).
  marks = import ./glyphs.nix { inherit lib; };

  keyFace = lib.types.submodule {
    options = {
      text = lib.mkOption {
        type = lib.types.str;
        description = "What the key's cap shows.";
      };
      wide = lib.mkOption {
        type = lib.types.bool;
        default = false;
        description = "Whether it's an icon mark, drawn wider than a letter and given room.";
      };
    };
  };

  glyph = lib.types.submodule {
    options = {
      glyph = lib.mkOption {
        type = lib.types.str;
        description = "The mark, in the monospace face.";
      };
      console = lib.mkOption {
        type = lib.types.str;
        description = "The mark a console font can draw, for a surface on the console.";
      };
      means = lib.mkOption {
        type = lib.types.str;
        default = "";
        description = "What the mark means, wherever it's drawn.";
      };
      turned = lib.mkOption {
        type = lib.types.bool;
        default = false;
        description = ''
          Whether the glyph is drawn turned a half turn about its ink's middle,
          for a shape the face draws only one way up. Its glyph then differs
          from the upright one's by a character that draws nothing.
        '';
      };
      pixels = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        description = ''
          The mark as a pixel drawing: its rows top to bottom, each as
          many cells as there are rows, . for clear and # for ink. A still
          character where a list has nothing to show touches its top and
          bottom rows and is centred across, so it stands as level as a
          glyph. The margin's animals stand on their bottom row instead,
          and are drawn in shades of the voice: = its shade, @ the outline,
          + its light, ' its highlight and o the eyes and nose. The made
          things that stand beside them are drawn the same in shades of
          the text, with ! a lamp lit, v what a screen shows and w a charge
          running out. Empty for none.
        '';
      };
    };
  };
in
{
  imports = [
    ./colour.nix
    ./space.nix
    ./type.nix
  ];

  options.jitsusama.theme = {
    name = lib.mkOption {
      type = lib.types.enum (lib.attrNames themes);
      default = "osaka-jade";
      description = "Which of core's themes to draw everything in.";
    };

    file = lib.mkOption {
      type = lib.types.path;
      default = themes.${cfg.name};
      defaultText = lib.literalMD "the file `jitsusama.theme.name` names";
      description = ''
        The theme file to draw everything in, for a theme of a machine
        repository's own. docs/design.md describes the format.
      '';
    };

    title = lib.mkOption {
      type = lib.types.str;
      default = theme.name or cfg.name;
      defaultText = lib.literalMD "the theme file's name";
      description = ''
        The theme's name as people read it, such as Osaka Jade: what a
        program that lists themes or palettes calls it.
      '';
    };

    appearance = lib.mkOption {
      type = lib.types.enum [
        "dark"
        "light"
      ];
      default = theme.appearance;
      defaultText = lib.literalMD "the theme file's";
      description = ''
        Whether the theme is light text on dark or dark on light, which
        programs and websites are told through the desktop's colour scheme.
      '';
    };

    icons = lib.mkOption {
      type = lib.types.str;
      default = theme.icons or "Yaru-sage";
      defaultText = lib.literalMD "the theme file's, or Yaru's sage";
      description = "The icon theme programs draw their icons from, one of Yaru's.";
    };

    motion = {
      spring = {
        damping = lib.mkOption {
          type = number;
          # Critically damped: as fast as a spring can settle without
          # overshooting, so nothing wobbles.
          default = given "motion" "damping" "1.0";
          description = "The spring's damping ratio: 1 settles without overshooting.";
        };
        stiffness = lib.mkOption {
          type = lib.types.ints.positive;
          # Covers 98% of the distance in about 150 ms.
          default = given "motion" "stiffness" 1600;
          description = "How stiff the spring is: stiffer is quicker.";
        };
        epsilon = lib.mkOption {
          type = number;
          default = given "motion" "epsilon" "0.001";
          description = "How close to still counts as stopped.";
        };
      };
      curve = lib.mkOption {
        type = lib.types.addCheck (lib.types.listOf number) (points: lib.length points == 4);
        # A fast start that eases out, so a thing is mostly there at once.
        default = given "motion" "curve" [
          "0.23"
          "1"
          "0.32"
          "1"
        ];
        description = "The cubic Bézier, x1 y1 x2 y2, for movements with a set duration.";
      };
      short = lib.mkOption {
        type = lib.types.ints.positive;
        default = given "motion" "short" 100;
        description = "Milliseconds for something leaving, or small: a close, a fade.";
      };
      medium = lib.mkOption {
        type = lib.types.ints.positive;
        default = given "motion" "medium" 150;
        description = "Milliseconds for something arriving: a window opening, a menu.";
      };
      long = lib.mkOption {
        type = lib.types.ints.positive;
        default = given "motion" "long" 250;
        description = "Milliseconds for something large and rare: a wallpaper, the lock screen.";
      };
      slowdown = lib.mkOption {
        type = number;
        default = given "motion" "slowdown" "1";
        description = "Slows every animation by this factor, to look at one closely.";
      };
    };

    marks = lib.mkOption {
      type = lib.types.attrsOf glyph;
      default = lib.recursiveUpdate marks (theme.marks or { });
      defaultText = lib.literalMD "pi's marks, with any the theme file changes";
      description = ''
        The marks every surface draws, by what they mean, each with a stand-in
        a console font can draw. A surface looks a mark up here and never
        types one of its own.
      '';
    };

    keys = lib.mkOption {
      type = lib.types.attrsOf keyFace;
      default = import ./keys.nix { mark = name: cfg.marks.${name}.glyph; };
      defaultText = lib.literalMD "the faces in keys.nix, wearing the theme's marks";
      description = ''
        How a key is drawn wherever a surface names one, by its xkb name: its
        own glyph where a proper one exists, its name where none does. A
        surface that draws a key looks it up here; a key not here is drawn
        as its name, and a letter as itself.
      '';
    };

    shape = {
      border = lib.mkOption {
        type = lib.types.ints.unsigned;
        # Picked in step 1's studio: a hairline that frames without weight.
        default = 1;
        description = "How wide, in pixels, the border around a window or a prompt is.";
      };
      radius = lib.mkOption {
        type = lib.types.ints.unsigned;
        # One unit: softened, never round. At two units Joel found "often too
        # much roundness" (2026-11-02), and a part's curve inside it wobbled.
        default = cfg.space.xs;
        defaultText = lib.literalMD "`space.xs`";
        description = "How round, in pixels, the corners of a window or a prompt are.";
      };
      gap = lib.mkOption {
        type = lib.types.ints.unsigned;
        # Twelve until 14 December 2026, then twice that at Joel's word that
        # day: "i am convinced that i will want larger margins and
        # in-between window padding to give my kitty some more room to be
        # expressive and for things to feel not so tight". The next step
        # up the same day, once he'd seen her in it: at 24 she stood two
        # and a half millimetres tall on his laptop, a pixel of the screen
        # to each of hers, and at 32 each of hers is two ("i don't want
        # her to completely take up the margin, but i don want her to take
        # up a good portion of it").
        default = cfg.space.xxl;
        defaultText = lib.literalMD "`space.xxl`";
        description = "The space, in pixels, between windows.";
      };
      inset = lib.mkOption {
        type = lib.types.ints.unsigned;
        default = cfg.space.xs;
        defaultText = lib.literalMD "`space.xs`";
        description = ''
          How far, in pixels, a part sits inside the border of the whole it
          belongs to, such as the launcher's selected row. A part's corners
          are the radius less the border and this, never below square: at the
          default radius, square.
        '';
      };
    };

    floating = {
      opacity = lib.mkOption {
        type = number;
        # A cloud that hints at what's beneath, solid enough that muted words
        # keep Lc 60 over the brightest patch of the wallpaper, blurred: at
        # 0.85 they fell to 59.6 there, and at 0.9 they hold 60.6.
        default = given "floating" "opacity" "0.9";
        description = ''
          How opaque a surface floating above the windows is, a launcher, a
          prompt, a notice or a meter, drawn in the deepest colour over a blur
          of what's beneath.
        '';
      };
      scrim = lib.mkOption {
        type = number;
        default = given "floating" "scrim" "0.6";
        description = ''
          How opaque the deepest colour is over everything behind a prompt,
          which stops the rest of the screen while it asks.
        '';
      };
      selection = lib.mkOption {
        type = number;
        default = given "floating" "selection" "0.6";
        description = "How opaque the selection is behind a selected row on a floating surface.";
      };
      shadows = lib.mkOption {
        type = lib.types.listOf (
          lib.types.submodule {
            options = {
              offset = lib.mkOption {
                type = lib.types.ints.unsigned;
                description = "How far below the surface, in pixels, the shadow falls.";
              };
              blur = lib.mkOption {
                type = lib.types.ints.unsigned;
                description = "How soft the shadow is, in pixels.";
              };
              opacity = lib.mkOption {
                type = number;
                description = "How dark the shadow is, from 0 to 1.";
              };
            };
          }
        );
        # A close, crisp one that sets the edge and a far, soft one that
        # lifts the surface, both light.
        default = given "floating" "shadows" [
          {
            offset = 1;
            blur = 2;
            opacity = "0.2";
          }
          {
            offset = 8;
            blur = 24;
            opacity = "0.25";
          }
        ];
        description = "The shadows under a floating surface, nearest first.";
      };
    };

    window = {
      opacity = lib.mkOption {
        type = number;
        # How far a page clears is the theme's to say, with the picture it
        # clears over (Joel, 2026-12-14: "the slightest amount of
        # transparency, to just vaguely hint at my wallpaper"). A theme that
        # says nothing clears by 8%, the most a page can and keep a
        # terminal's words at Lc 75 over a picture nothing is said of, white
        # included (76.0, and 74.9 at 0.90). One that says how light its
        # picture gets (wallpaper.lightest) is held over that instead and
        # can clear further: Osaka Jade's page is clear by 12% over its
        # woods, which Joel picked on his own screen beside the 8% he had,
        # and keeps 75.6 over the lightest they hold. The page another
        # machine is drawn on is held as this one's is (colour.nix,
        # elsewhere). What's made to just hold on the page itself gives a
        # little up where the picture is bright, and isn't held through it
        # at its own bar, since no page that clears at all could keep a
        # colour made to just pass. The hold on the words bounds it instead,
        # since a page can get no lighter than keeps them at Lc 75: at
        # Osaka Jade's 0.88, a step short of that, over the lightest its
        # woods hold, muted, Lc 60.8 on the page, reads 57.4, and a
        # program's blue, yellow and bright black, 4.5:1 to 4.8:1, read
        # 3.5:1 to 3.8:1. A machine that names a picture of its own is held
        # over white until it says that picture's ends, so it clears by the
        # 8% that holds over white and not by what the theme said of its
        # own picture, and builds as it did.
        # One whose theme keeps its page more whole than that keeps the
        # theme's: over another picture a page never clears further than
        # its theme said, and what isn't a number is left for its type to
        # refuse.
        default =
          let
            said = given "window" "opacity" "0.92";
          in
          if ownPicture || !number.check said || builtins.fromJSON said >= 0.92 then said else "0.92";
        defaultText = lib.literalMD ''
          the theme's over its own picture, or 0.92; over another, the theme's where that is 0.92
          or more, or 0.92
        '';
        description = ''
          How opaque the ground of a window that lets the desktop's picture
          through is, a terminal's page: clear enough to hint at the picture,
          with its text and marks drawn whole. Every other window is opaque,
          and so is a terminal's where the theme has no picture. A terminal's
          words are held to read through it over the lightest and the darkest
          the picture gets (wallpaper.lightest, wallpaper.darkest). What a
          theme says here is for its own picture: a machine that names
          another gets 0.92 unless it says, or the theme's where that is
          more whole.
        '';
      };
    };

    wallpaper =
      let
        picture =
          key: where:
          lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = given "wallpaper" key null;
            description = ''
              The picture behind ${where}: its path in the wallpapers collection
              (github:Jitsusama/wallpapers.nix), such as
              landscapes/glowing-city-green.png, or an absolute path to any
              picture. Null draws the deepest colour instead.
            '';
          };
        # An end of the desktop's picture. A theme that names none is held
        # over the end of what a screen can show (behind.nix), and so is a
        # machine that names a picture other than its theme's and no end of
        # it: the theme's ends are those of the theme's picture alone.
        end =
          key: most: unsaid:
          lib.mkOption {
            type = lib.types.strMatching "#[0-9A-Fa-f]{6}";
            default = if ownPicture then given "wallpaper" key unsaid.colour else unsaid.colour;
            defaultText = lib.literalMD "the theme's, of its picture; ${unsaid.name} of another";
            description = ''
              The ${most} red, green and blue any part of the desktop's picture
              holds, as one colour. A terminal's words are held to read through
              its page over it (window.opacity). For the theme's own picture the
              theme says it, of the picture core's own lock of the wallpapers
              holds, and for the theme core's machines draw by default a check
              reads that picture to see that no part of it lies past it. A
              machine that moves the wallpapers to another revision says the
              ends of what it shows itself. A theme that doesn't say is held over
              ${unsaid.name}, and so is a machine that names another picture
              without saying that picture's own, which nothing reads.
            '';
          };
      in
      {
        desktop = picture "desktop" "every workspace, standing still while they move";
        lightest = end "lightest" "most" behind.lightest;
        darkest = end "darkest" "least" behind.darkest;
        lock = picture "lock" "the lock screen's time and field";
        shadows = lib.mkOption {
          type = lib.types.listOf (
            lib.types.submodule {
              options = {
                x = lib.mkOption {
                  type = lib.types.int;
                  description = "How far right of the text, in pixels, the shadow falls.";
                };
                y = lib.mkOption {
                  type = lib.types.int;
                  description = "How far below the text, in pixels, the shadow falls.";
                };
                blur = lib.mkOption {
                  type = lib.types.ints.unsigned;
                  description = "How soft the shadow is, in pixels.";
                };
                opacity = lib.mkOption {
                  type = number;
                  description = "How dark the shadow is, from 0 to 1.";
                };
              };
            }
          );
          # A crisp one set off down and right, which gives each letter an
          # edge, and a soft one around it, which keeps a bright patch of the
          # picture from reaching the letters.
          default = given "wallpaper" "shadows" [
            {
              x = 1;
              y = 2;
              blur = 2;
              opacity = "0.85";
            }
            {
              x = 0;
              y = 1;
              blur = 16;
              opacity = "0.6";
            }
          ];
          description = ''
            The shadows, in the shadow colour, that lift text set straight on
            a picture, the lock screen's time, so it reads while the picture
            shows whole. Nearest first.
          '';
        };
        halo = lib.mkOption {
          type = lib.types.listOf (
            lib.types.submodule {
              options = {
                blur = lib.mkOption {
                  type = lib.types.ints.unsigned;
                  description = "How far the shadow spreads round the letters, in pixels.";
                };
                opacity = lib.mkOption {
                  type = number;
                  description = "How dark the shadow is, from 0 to 1.";
                };
              };
            }
          );
          # Stacked from tight to wide, each nearly opaque, so the shade is
          # all but solid at the ink and feathers out to nothing, with no
          # edge of its own.
          default = given "wallpaper" "halo" (
            map
              (blur: {
                inherit blur;
                opacity = "0.95";
              })
              [
                1
                2
                3
                4
                5
                6
                8
                10
                13
                16
                24
                40
              ]
          );
          description = ''
            The shadows, in the shadow colour and centred on the letters, that
            hold text off whatever is behind it when that may be a picture or
            a window: the overview's status, which lies over the workspaces.
            Tightest first.
          '';
        };
      };
  };

  # The whole theme, for a program that reads JSON rather than having a file
  # of its own written: pi, a script, the stick's guide.
  config.xdg.configFile."jitsusama/theme.json".text = builtins.toJSON {
    inherit (cfg)
      colours
      terminal
      syntax
      shades
      font
      space
      motion
      shape
      floating
      window
      wallpaper
      appearance
      icons
      ;
    inherit (cfg.type) mono sans;
    # Each level with its size in points worked out, as the shell's Theme
    # gives it, for a program that sets its own text, such as the reader.
    levels = lib.mapAttrs (
      _: level:
      let
        size = step: builtins.fromJSON cfg.type.${level.face}.${step};
      in
      level
      // {
        inherit (cfg.font.${level.face}) family;
        size = size level.step;
        wallpaper = if level.wallpaper == null then null else size level.wallpaper;
      }
    ) cfg.type.levels;
    name = cfg.title;
    # Whether a mark is turned goes too, since a program drawing the glyph
    # bare would draw the down triangle pointing up.
    marks = lib.mapAttrs (_: mark: { inherit (mark) glyph console turned; }) cfg.marks;
  };

  # The theme for a website, which a site copies whole rather than retyping
  # the theme's values (web/web.nix).
  config.xdg.dataFile."jitsusama/web".source = import ./web/web.nix { inherit pkgs cfg themes; };

  # Joel's aesthetic, for every agent on the machine, so one designing
  # anything in any repository builds to it rather than to its own taste,
  # with the design document beside it for the system built from it; and
  # how a website is built to it, with its references.
  config.home.file = lib.listToAttrs (
    lib.concatMap
      (skills: [
        (lib.nameValuePair "${skills}/aesthetic/SKILL.md" { source = ./SKILL.md; })
        (lib.nameValuePair "${skills}/aesthetic/design.md" { source = ../../docs/design.md; })
        (lib.nameValuePair "${skills}/web-design" { source = ./web/skill; })
      ])
      [
        ".pi/agent/skills"
        ".claude/skills"
      ]
  );
}
