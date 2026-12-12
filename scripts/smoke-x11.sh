#!/usr/bin/env bash
# Exercise the compiled program with a private display, session bus and desktop entry.
set -euo pipefail
binary=$(realpath "${1:-target/debug/sillage}")
test -x "$binary"
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
export HOME=$sandbox XDG_CONFIG_HOME=$sandbox/config XDG_DATA_HOME=$sandbox/data
export XDG_CACHE_HOME=$sandbox/cache XDG_RUNTIME_DIR=$sandbox/run
export GTK_A11Y=none WEBKIT_DISABLE_DMABUF_RENDERER=1 GDK_BACKEND=x11 XDG_CURRENT_DESKTOP=GNOME
unset WAYLAND_DISPLAY
mkdir -p -m 700 "$XDG_RUNTIME_DIR" "$XDG_DATA_HOME/applications"
cat > "$XDG_DATA_HOME/applications/sillage-fixture.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=SillageSmokeFixture
Exec=/usr/bin/touch $sandbox/launched
DESKTOP
timeout 40 xvfb-run -a -s "-screen 0 1600x1000x24 -dpi 96" dbus-run-session -- bash -eu -s "$binary" <<'SESSION'
scripts/summon-linux.sh "$1" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
focus() {
    window=$(timeout 15 xdotool search --sync --onlyvisible --name '^Sillage$' | head -1)
    test -n "$window"
    xdotool windowfocus --sync "$window"
}
assert_clipboard() {
    for _ in {1..50}; do
        if test "$(timeout 1 xclip -o -selection clipboard 2>/dev/null || true)" = "$1"; then return 0; fi
        sleep .05
    done
    echo "Expected clipboard to contain $1" >&2
    return 1
}
focus
xdotool key ctrl+k Escape
xdotool type '2+3*4'
xdotool key Return
assert_clipboard 14
xdotool key Escape
xdotool type 'SillageSmokeFixture'
xdotool key Return
for _ in {1..100}; do
    if test -f "$HOME/launched"; then break; fi
    sleep .03
done
test -f "$HOME/launched"
"$1"
focus
xdotool key ctrl+comma Escape
xdotool type '6*7'
xdotool key Return
assert_clipboard 42
if command -v gdbus >/dev/null; then
    xdotool key Escape Escape
    for _ in {1..100}; do
        if ! xdotool search --onlyvisible --name '^Sillage$' >/dev/null; then break; fi
        sleep .03
    done
    # Fail if the shortcut would start another process instead of waking this one.
    scripts/summon-linux.sh /bin/false
    focus
fi
xdotool key ctrl+q
wait "$pid"
SESSION
