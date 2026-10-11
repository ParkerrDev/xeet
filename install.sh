#!/bin/bash
# xeet on Omarchy: the program, and a box on a key to post from. Nothing here
# needs root. Safe to re-run.
#
#   ~/.local/bin/xeet                    the program
#   ~/.config/omarchy/plugins/xeet       the compose box (omarchy/)
#   ~/.config/hypr/bindings.lua          Super+Shift+Alt+X opens it
#
# Yours to do afterwards: the four keys of your X developer app, in
# ~/.config/xeet/config.toml (`xeet setup` shows the shape).
set -euo pipefail
HERE=$(dirname "$(readlink -f "$0")")
BIN=$HOME/.local/bin
BINDINGS=$HOME/.config/hypr/bindings.lua

say() { printf '\033[1m%s\033[0m\n' "$*"; }

say "Building"
(cd "$HERE" && cargo build --release --quiet)
mkdir -p "$BIN"
# By rename, so a running copy is never written into.
install -m 0755 "$HERE/target/release/xeet" "$BIN/.xeet.new"
mv -f "$BIN/.xeet.new" "$BIN/xeet"
echo "  $BIN/xeet"

# The rest is Omarchy's: without it the program alone is the whole install.
if [ ! -d "$HOME/.config/omarchy" ]; then
  echo "  No Omarchy here: the compose box and its key are left out."
  exit 0
fi

say "Compose box"
mkdir -p "$HOME/.config/omarchy/plugins"
ln -sfn "$HERE/omarchy" "$HOME/.config/omarchy/plugins/xeet"
if command -v omarchy-plugin-enable >/dev/null && omarchy-shell shell ping >/dev/null 2>&1; then
  omarchy-shell shell rescanPlugins >/dev/null 2>&1 || true
  omarchy-plugin-enable xeet >/dev/null 2>&1 || true
fi
echo "  ~/.config/omarchy/plugins/xeet"

say "Key"
if [ -f "$BINDINGS" ] && ! grep -q 'shell toggle xeet' "$BINDINGS"; then
  cat >>"$BINDINGS" <<'LUA'

-- xeet: post to X from a box. It takes the key of Omarchy's own "X Post",
-- which opened the compose page in a web app.
hl.unbind("SUPER + SHIFT + ALT + X")
o.bind("SUPER + SHIFT + ALT + X", "Post to X", "omarchy-shell shell toggle xeet")
LUA
  echo "  Super+Shift+Alt+X (added to $BINDINGS)"
else
  echo "  Super+Shift+Alt+X"
fi
