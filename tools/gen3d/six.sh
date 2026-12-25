#!/bin/bash
T=$(cd "$(dirname "$0")" && pwd); M=$(dirname "$(git -C "$T" rev-parse --path-format=absolute --git-common-dir)"); cd "$M/build/gen3d"; PY=ComfyUI/.venv/bin/python
ang(){ $PY qwen.py mv/$1-$2$5.png "<sks> $3 eye-level shot medium shot" mv/$1-f$4.png --angle --seed $5; }
for s in 1 2; do ang yamamoto left "left side view" 3 $s; ang yamamoto back "back view" 3 $s; ang lille left "left side view" 3 $s; ang lille back "back view" 3 $s; done
for s in 1 3; do ang hisagi right "right side view" 2 $s; ang kenpachi left "left side view" 3 $s; ang kenpachi back "back view" 3 $s; done
montage mv/yamamoto-left[12].png mv/yamamoto-back[12].png mv/lille-left[12].png mv/lille-back[12].png mv/hisagi-right[13].png mv/kenpachi-left[13].png mv/kenpachi-back[13].png -tile 4x -geometry 420x420+2+2 mv/six.png
