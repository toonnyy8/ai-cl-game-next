"""up.py IN.png OUT.png : x4 with the anime upscaler through ComfyUI, the alpha by Lanczos."""
import sys,json,time,urllib.request,os
from PIL import Image
G=os.path.dirname(os.path.abspath(__file__)); C=G+'/ComfyUI'; U='http://127.0.0.1:8199'
im=Image.open(sys.argv[1]).convert('RGBA'); bg=Image.new('RGBA',(im.width+16,im.height+16),(0,0,0,255)); bg.alpha_composite(im,(8,8)); bg.convert('RGB').save(C+'/input/up.png')
P={'i':{'class_type':'LoadImage','inputs':{'image':'up.png'}},'m':{'class_type':'UpscaleModelLoader','inputs':{'model_name':'RealESRGAN_x4plus_anime_6B.pth'}},'u':{'class_type':'ImageUpscaleWithModel','inputs':{'upscale_model':['m',0],'image':['i',0]}},'s':{'class_type':'SaveImage','inputs':{'images':['u',0],'filename_prefix':'up/'+str(int(time.time()*1000))}}}
pid=json.load(urllib.request.urlopen(urllib.request.Request(U+'/prompt',json.dumps({'prompt':P}).encode(),{'Content-Type':'application/json'})))['prompt_id']
for _ in range(120):
    h=json.load(urllib.request.urlopen(U+'/history/'+pid))
    if pid in h: break
    time.sleep(1)
f=h[pid]['outputs']['s']['images'][0]; o=Image.open(f"{C}/output/{f['subfolder']}/{f['filename']}").convert('RGBA').crop((32,32,32+4*im.width,32+4*im.height))
a=Image.new('L',bg.size,0); a.paste(im.getchannel('A'),(8,8)); a=a.resize((4*bg.width,4*bg.height),Image.BICUBIC).crop((32,32,32+4*im.width,32+4*im.height)); o.putalpha(a); o.save(sys.argv[2]); print(sys.argv[2],o.size)
