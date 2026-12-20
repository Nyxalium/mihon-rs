#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
JAVA="$DIR/jre/bin/java"
if [ ! -x "$JAVA" ]; then
    JAVA="java"
fi
CP="$(find "$DIR/libs" -name '*.jar' -print | paste -sd: -)"
find "$DIR/src" -name '*.java' -print > "$DIR/sources.txt"
mkdir -p "$DIR/classes"
"$JAVA" -jar "$DIR/ecj.jar" -nowarn -encoding UTF-8 -source 17 -target 17 -cp "$CP" -d "$DIR/classes" @"$DIR/sources.txt"
echo "Bridge compiled to $DIR/classes"
