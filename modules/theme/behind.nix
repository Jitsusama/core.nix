# The lightest and the darkest a picture behind a window can be. A window
# that lets its picture through is read over whatever the picture holds
# there, so the theme holds its text over the lightest and the darkest its
# picture gets (colour.nix). A theme says those of its own picture
# (home.nix, wallpaper.lightest and darkest); these stand for one that
# doesn't, and a check that reads such a window's page puts one of them
# behind it, where a page cleared too far shows most. They are no look of
# the theme's: they are the ends of what a screen can show.
{
  lightest = {
    name = "white";
    colour = "#ffffff";
  };
  darkest = {
    name = "black";
    colour = "#000000";
  };
}
