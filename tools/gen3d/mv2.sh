#!/bin/bash
cd /media/8tsp/projects/ai-cl-game-next/build/gen3d; PY=ComfyUI/.venv/bin/python; f=${1:-mv/f2.png}; t=${2:-a}
for v in "left side view" "right side view" "back view"; do k=${v%% *}
for s in 1 2; do $PY qwen.py mv/$t-$k$s.png "<sks> $v eye-level shot medium shot" $f --angle --seed $s; done; done
montage mv/$t-left1.png mv/$t-right1.png mv/$t-back1.png mv/$t-left2.png mv/$t-right2.png mv/$t-back2.png -tile 3x -geometry 480x480+3+3 mv/$t-views.png
