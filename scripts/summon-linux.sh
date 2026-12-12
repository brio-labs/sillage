#!/bin/sh
# A desktop shortcut can wake the resident launcher without loading WebKit
# into a second process. Fall back to the normal single-instance entry point.
set -eu
if gdbus call --session --timeout 1 \
    --dest io.github.briolabs.sillage.SingleInstance \
    --object-path /io/github/briolabs/sillage/SingleInstance \
    --method org.SingleInstance.DBus.ExecuteCallback '[]' '' >/dev/null 2>&1
then
    exit 0
fi
exec "${1:-$(dirname "$0")/../target/release/sillage}"
