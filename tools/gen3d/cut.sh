#!/bin/bash
# cut.sh CHAR OUT "x,y x,y ..." : a polygon in the 1800 px trimmed sheet's px -> the source's px, cut out
T=$(cd "$(dirname "$0")" && pwd); M=$(dirname "$(git -C "$T" rev-parse --path-format=absolute --git-common-dir)"); R=$M/.refs; case $1 in lille) f=$R/lille/face.png;; *) C=${1^}; f=$R/faces/$1/${C}_Anime_Face.png;; esac
uv run -q --no-project --python 3.12 --with numpy --with pillow python - "$f" "$2" $3 <<'P'
import sys
from PIL import Image, ImageDraw
import numpy as np
im=Image.open(sys.argv[1]).convert('RGBA'); a=np.asarray(im); ys,xs=np.where((a[...,3]>40)&(a[...,:3].min(-1)<250) if a[...,3].min()>250 else a[...,3]>40)
k=(xs.max()-xs.min()+1)/1800; ox,oy=xs.min(),ys.min()
p=[tuple(float(v)*k for v in q.split(',')) for q in sys.argv[3:]]; p=[(x+ox,y+oy) for x,y in p]
m=Image.new('L',(im.width*4,im.height*4),0); ImageDraw.Draw(m).polygon([(4*x,4*y) for x,y in p],fill=255); m=np.asarray(m.resize(im.size,Image.LANCZOS))
b=a.copy(); b[...,3]=np.minimum(a[...,3],m); x0,y0=[int(min(q[i] for q in p)) for i in (0,1)]; x1,y1=[int(max(q[i] for q in p))+1 for i in (0,1)]
o=Image.fromarray(b).crop((x0,y0,x1,y1)); o=o.crop(o.getchannel('A').getbbox()); o.save(sys.argv[2]); print(sys.argv[2],o.size)
P
