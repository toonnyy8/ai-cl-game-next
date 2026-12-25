#!/bin/bash
# mv3.sh NAME seeds... : Pixal3D from mv/m-{front,left,back,right}.png
T=$(cd "$(dirname "$0")" && pwd); M=$(dirname "$(git -C "$T" rev-parse --path-format=absolute --git-common-dir)"); cd "$M/build/gen3d"; PY=ComfyUI/.venv/bin/python; N=$1; shift; r=()
for s in "$@"; do $PY gen.py $N-$s mv/m-front.png mv/m-left.png mv/m-back.png mv/m-right.png --seed $s --res ${RES:-1024} --fov ${FOV:-20} | grep -v default; blender -b --factory-startup -P view.py -- $PWD/out/$N-$s.glb $PWD/out/$N-$s.png 2>&1 | grep Error; r+=(out/$N-$s.png); done
montage "${r[@]}" -tile 1x -geometry 1500x+0+3 out/$N.png
