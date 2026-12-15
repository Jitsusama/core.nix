#!/usr/bin/env bash
# The body of the-picture-is-within-its-ends: the picture behind the desktop
# holds no more red, green or blue anywhere than the theme's
# wallpaper.lightest, and no less than its wallpaper.darkest. A terminal's
# words are held through its page over those two colours (colour.nix), which
# holds them over every part of the picture only while that's so. It takes
# the picture, the name the theme gives it, and the two colours as #rrggbb,
# and needs ImageMagick's magick on its path.
#
#   the-picture-is-within-its-ends.sh <picture> <name> <lightest> <darkest>
set -euo pipefail

if (($# != 4)); then
  echo "the check takes 4 arguments, given $#: $*"
  exit 1
fi
picture=$1
name=$2
lightest=$3
darkest=$4

least='%[fx:round(255*minima.r)] %[fx:round(255*minima.g)] %[fx:round(255*minima.b)]'
most='%[fx:round(255*maxima.r)] %[fx:round(255*maxima.g)] %[fx:round(255*maxima.b)]'
# Read as red, green and blue whatever the picture is kept as: one kept in
# greys has no green or blue of its own to measure.
measured=$(magick "$picture" -alpha off -colorspace sRGB -format "$least $most\n" info:)
# Six levels or nothing: fewer would leave a level unread, and one unread
# compares as if the picture held nothing past its end. So would one
# written as bash can't count, 08, or as no level is, 256.
level='(0|[1-9][0-9]?|1[0-9][0-9]|2[0-4][0-9]|25[0-5])'
if [[ ! $measured =~ ^$level(\ $level){5}$ ]]; then
  echo "The desktop's picture, $name, wasn't measured: magick said '$measured',"
  echo "where its least and most red, green and blue are six levels from 0 to 255."
  exit 1
fi
read -r r g b R G B <<< "$measured"
# Each colour's red, green and blue, from 0 to 255.
lr=$((16#${lightest:1:2})) lg=$((16#${lightest:3:2})) lb=$((16#${lightest:5:2}))
dr=$((16#${darkest:1:2})) dg=$((16#${darkest:3:2})) db=$((16#${darkest:5:2}))

past=
if ((R > lr || G > lg || B > lb)); then
  past+="its most red, green and blue are $R $G $B, past the $lr $lg $lb of "
  past+="wallpaper.lightest, $lightest. "
fi
if ((r < dr || g < dg || b < db)); then
  past+="its least red, green and blue are $r $g $b, past the $dr $dg $db of "
  past+="wallpaper.darkest, $darkest. "
fi
if [[ -n $past ]]; then
  echo "The desktop's picture, $name, isn't within what the theme says: $past"
  echo "A terminal's words are held through its page over those two, so say the picture's own."
  exit 1
fi
