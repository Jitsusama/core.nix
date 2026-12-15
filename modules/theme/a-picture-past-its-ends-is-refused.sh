#!/usr/bin/env bash
# The body of a-picture-past-its-ends-is-refused: the check that reads the
# desktop's picture (the-picture-is-within-its-ends.sh) refuses a picture
# one level past either end, in red, in green and in blue, by that end's
# name and no other; passes one that reaches both ends; reads a picture
# kept in greys as the colours it shows; and refuses a measurement that
# isn't six levels from 0 to 255. It takes that check's script, draws its
# own pictures, and needs ImageMagick's magick on its path.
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

# One level more than the lightest holds, of red, of green and of blue in
# turn, and nothing under the darkest.
for lighter in '#ddc58a' '#dcc68a' '#dcc58b'; do
  draw lighter.png "$lighter" "$darkest"
  read_picture lighter.png
  ((ended != 0)) || wrong "A picture holding $lighter, a level past its lightest, passed."
  [[ $said == *wallpaper.lightest* ]] || wrong "Holding $lighter, it wasn't refused by lightest."
  [[ $said != *wallpaper.darkest* ]] || wrong "Holding $lighter, it was said past its darkest."
done

# One level less than the darkest holds, of each in turn, and nothing over
# the lightest.
for darker in '#080f0d' '#090e0d' '#090f0c'; do
  draw darker.png "$lightest" "$darker"
  read_picture darker.png
  ((ended != 0)) || wrong "A picture holding $darker, a level past its darkest, passed."
  [[ $said == *wallpaper.darkest* ]] || wrong "Holding $darker, it wasn't refused by darkest."
  [[ $said != *wallpaper.lightest* ]] || wrong "Holding $darker, it was said past its lightest."
done

# A picture kept in greys, which has no green or blue of its own to
# measure: one within the lightest's red and past its green and blue, so
# it's refused by its lightest only where those two are read as the grey,
# and by its darkest where they're read as nothing.
magick -size 2x1 'xc:gray(200)' -colorspace Gray grey.png
read_picture grey.png
((ended != 0)) || wrong "A grey picture past its lightest in green and blue passed."
[[ $said == *wallpaper.lightest* ]] || wrong "A grey picture wasn't read as the colours it shows."
[[ $said != *wallpaper.darkest* ]] || wrong "A grey picture's green and blue were read as none."

# A magick that says three levels where six are asked, one that writes a
# level as bash can't count, and one that says a level past 255.
stand_in=0
for measurement in '1 2 3' '08 15 13 220 197 138' '9 15 13 220 197 256'; do
  stand_in=$((stand_in + 1))
  mkdir "says-$stand_in"
  printf '%s\n' "#!$BASH" "echo '$measurement'" > "says-$stand_in/magick"
  chmod +x "says-$stand_in/magick"
  finds=$PWD/says-$stand_in:$PATH
  read_picture within.png
  ((ended != 0)) || wrong "A measurement of '$measurement' passed."
  [[ $said == *"wasn't measured"* ]] || wrong "'$measurement' wasn't refused as no measurement."
done
