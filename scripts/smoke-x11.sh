#!/usr/bin/env bash
# Exercise the compiled program with a private display, session bus and desktop entry.
set -euo pipefail
binary=$(realpath "${1:-target/debug/sillage}")
test -x "$binary"
sandbox=$(mktemp -d)
cleanup() {
    # The private desktop portal releases its FUSE mount after the bus exits.
    for _ in {1..100}; do
        if ! mountpoint -q "$sandbox/run/doc"; then break; fi
        sleep .03
    done
    rm -rf --one-file-system -- "$sandbox"
}
trap cleanup EXIT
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
assert_hidden() {
    for _ in {1..100}; do
        if ! xdotool search --onlyvisible --name '^Sillage$' >/dev/null; then return; fi
        sleep .03
    done
    echo "Expected the launcher to be hidden" >&2
    exit 1
}
assert_compact() {
    for _ in {1..100}; do
        if xdotool getwindowgeometry --shell "$window" | grep -q '^HEIGHT=90$'; then return; fi
        sleep .03
    done
    echo "Expected a compact launcher" >&2
    exit 1
}
focus
assert_compact
xdotool type '2+3*4'
xdotool key shift+Return
assert_clipboard 14
xdotool key Escape
assert_hidden
"$1"
focus
assert_compact
xdotool type 'SillageSmokeFixture'
xdotool key Return
for _ in {1..100}; do
    if test -f "$HOME/launched"; then break; fi
    sleep .03
done
test -f "$HOME/launched"
assert_hidden
"$1"
focus
assert_compact
xdotool key ctrl+comma Escape
xdotool type '6*7'
xdotool key Return
assert_clipboard 42
assert_hidden
if [ -n "${SILLAGE_TEST_STANDBY:-}" ]; then
    # In debug builds the idle timer expires after two seconds.
    for _ in {1..150}; do
        if ! xdotool getwindowgeometry "$window" >/dev/null 2>&1; then break; fi
        sleep .04
    done
    if xdotool getwindowgeometry "$window" >/dev/null 2>&1; then exit 1; fi
    assert_clipboard 42
fi
if command -v gdbus >/dev/null; then
    # Fail if the shortcut would start another process instead of waking this one.
    scripts/summon-linux.sh /bin/false
else
    "$1"
fi
focus
assert_compact
xdotool type '7*9'
xdotool key shift+Return
assert_clipboard 63
xdotool key ctrl+q
wait "$pid"
SESSION
