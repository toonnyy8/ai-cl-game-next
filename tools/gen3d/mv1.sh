#!/bin/bash
T=$(cd "$(dirname "$0")" && pwd); M=$(dirname "$(git -C "$T" rev-parse --path-format=absolute --git-common-dir)"); cd "$M/build/gen3d"; PY=ComfyUI/.venv/bin/python; mkdir -p mv
F="Redraw the character of image 1 as a clean 3D model turnaround reference: only the head and a short bare neck, seen exactly from the front, head upright and level, looking straight ahead, mouth closed, calm frown, both ears visible. Keep his face, narrow brown eyes, eyebrows and short spiky orange hair exactly the same. Anime cel shading, flat even light, plain light grey background, no clothes, no collar."
$PY qwen.py mv/f1.png "$F" in/if-4x.png --seed 1
$PY qwen.py mv/f2.png "$F Image 2 is the same head from a three-quarter view." in/if-4x.png in/iq-4x.png --seed 2
$PY qwen.py mv/f3.png "$F Image 2 is the same head from a three-quarter view." in/if-4x.png in/iq-4x.png --seed 3
montage in/if-4x.png mv/f1.png mv/f2.png mv/f3.png -background '#c8c8cc' -tile 4x -geometry 480x480+3+3 mv/fronts.png
