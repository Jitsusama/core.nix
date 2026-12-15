#!/usr/bin/env bash
# The body of a-picture-past-its-ends-is-refused: the check that reads the
# desktop's picture (the-picture-is-within-its-ends.sh) refuses a picture
# one level past either end by that end's name and no other, passes one that
# reaches both ends, and refuses a measurement that isn't six levels. It
# takes that check's script, draws its own pictures, and needs ImageMagick's
# magick on its path.
#
#   a-picture-past-its-ends-is-refused.sh <the-picture-is-within-its-ends.sh>
set -euo pipefail

if (($# != 1)); then
  echo "the check takes 1 argument, given $#: $*"
  exit 1
fi
reads=$1
lightest='#dcc58a'
darkest='#090f0d'
# The path the check under test finds magick on.
finds=$PATH

# Draws a picture of two pixels, one of each colour given.
draw() {
  magick -size 1x1 "xc:$2" -size 1x1 "xc:$3" +append "PNG24:$1"
}

# Runs the check over a picture, keeping what it said and how it ended.
said=
ended=0
read_picture() {
  ended=0
  said=$(PATH=$finds "$BASH" "$reads" "$1" a-picture "$lightest" "$darkest" 2>&1) || ended=$?
}

wrong() {
  echo "$1"
  echo "The check said: ${said:-nothing}"
  exit 1
}

draw within.png "$lightest" "$darkest"
read_picture within.png
((ended == 0)) || wrong "A picture that reaches both ends and no further was refused."

# One level more green than the lightest, and nothing under the darkest.
draw lighter.png '#dcc68a' "$darkest"
read_picture lighter.png
((ended != 0)) || wrong "A picture a level past its lightest passed."
[[ $said == *wallpaper.lightest* ]] || wrong "Past its lightest, it wasn't refused by that name."
[[ $said != *wallpaper.darkest* ]] || wrong "Past its lightest alone, it was said past its darkest."

# One level less blue than the darkest, and nothing over the lightest.
draw darker.png "$lightest" '#090f0c'
read_picture darker.png
((ended != 0)) || wrong "A picture a level past its darkest passed."
[[ $said == *wallpaper.darkest* ]] || wrong "Past its darkest, it wasn't refused by that name."
[[ $said != *wallpaper.lightest* ]] || wrong "Past its darkest alone, it was said past its lightest."

# A magick that says three levels where six are asked.
mkdir short
printf '%s\n' "#!$BASH" 'echo "1 2 3"' > short/magick
chmod +x short/magick
finds=$PWD/short:$PATH
read_picture within.png
((ended != 0)) || wrong "A measurement of three levels passed."
[[ $said == *"wasn't measured"* ]] || wrong "A measurement of three levels wasn't refused as one."
