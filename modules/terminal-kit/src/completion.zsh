#compdef NAME
# zsh's completion for NAME, which `NAME completion zsh` writes. It holds
# no word of NAME's own: on Tab it gives NAME the line's words up to the
# one being typed, and offers each line NAME answers, a word, a tab and
# what it means, in help's order. No word is run as code: each goes to
# zsh's own completing function, which quotes it as it's put on the line.

_NAME() {
  local -a typed offered
  local line word
  # Each word as it would reach NAME, its quoting taken off. The last is
  # the one being typed, empty where the cursor stands after a space.
  typed=("${(@Q)words[2,CURRENT]}")
  for line in "${(@f)$(NAME __complete -- "${typed[@]}" 2>/dev/null)}"; do
    word=${line%%$'\t'*}
    [[ -n $word ]] || continue
    # A colon parts a word from its meaning for _describe, so one within
    # the word is escaped.
    if [[ $line == *$'\t'?* ]]; then
      offered+=("${word//:/\\:}:${line#*$'\t'}")
    else
      offered+=("${word//:/\\:}")
    fi
  done
  (( ${#offered} )) || return 1
  _describe -V -t words word offered
}

_NAME "$@"
