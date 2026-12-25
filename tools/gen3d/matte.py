"""matte.py IN OUT [--flip] : the plain ground to alpha (flood from the border), cropped"""
import sys
from PIL import Image, ImageDraw, ImageFilter, ImageOps
import numpy as np
im=Image.open(sys.argv[1]).convert('RGB'); im=ImageOps.mirror(im) if '--flip' in sys.argv else im
f=im.copy(); K=(255,0,255)
for x in range(0,im.width,64):
    for y in (0,):  # (never from the bottom: a beard or a neck may run out there)
        if f.getpixel((x,y))!=K: ImageDraw.floodfill(f,(x,y),K,thresh=26)
for y in range(0,im.height,64):
    for x in (0,im.width-1):
        if f.getpixel((x,y))!=K: ImageDraw.floodfill(f,(x,y),K,thresh=26)
a=np.all(np.asarray(f)==K,axis=2)
from scipy import ndimage as nd
l,k=nd.label(~a); big=1+np.argmax(np.bincount(l.ravel())[1:]); a=l!=big  # (the largest piece: no signature)
m=Image.fromarray(np.where(a,0,255).astype('uint8')).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(.8))
im=im.convert('RGBA'); im.putalpha(m); im=im.crop(m.point(lambda v:255 if v>99 else 0).getbbox()); im.save(sys.argv[2]); print(sys.argv[2],im.size)
