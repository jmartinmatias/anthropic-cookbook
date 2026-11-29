#!/usr/bin/env bash
# End-to-end demo on the three sample transcripts. Needs the model server on the MacBook Pro.
# Writes to demo-data/ so your real data/ is untouched. Run from the volley-coach folder.
set -euo pipefail
cat > demo-config.toml <<CONF
[paths]
data_dir = "demo-data"
index_dir = "demo-data/index"
video_meta = "examples/videos.csv"
[search]
use_embeddings = false
CONF
if [ -f config.toml ]; then grep -A3 '^\[llm\]' config.toml >> demo-config.toml || true; fi
C="--config demo-config.toml"
python -m coach $C doctor
python -m coach $C ingest examples/transcripts
python -m coach $C index
python -m coach $C tag
python -m coach $C drills
python -m coach $C find-drills --players 10 --have net,cones,targets
python -m coach $C plan --minutes 60 --players 10 --have net,cones,targets --level beginner --age u14 --focus receive,serve
python -m coach $C ask "My passers swing their arms. What do I do?"
