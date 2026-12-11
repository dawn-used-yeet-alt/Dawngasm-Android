#!/bin/sh
export LD_LIBRARY_PATH="/usr/lib/dawngasm${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export PATH="/usr/lib/dawngasm${PATH:+:$PATH}"
exec /usr/lib/dawngasm/Dawngasm "$@"
