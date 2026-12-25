"""qwen.py OUT.png "prompt" ref1.png [ref2 ref3] [--angle] [--seed N] [--steps 8] : Qwen-Image-Edit 2511 through ComfyUI; --angle adds the multi-angle LoRA"""
import sys,json,time,urllib.request,os,argparse
from PIL import Image
G=os.path.dirname(os.path.abspath(__file__)); C=G+'/ComfyUI'; U='http://127.0.0.1:8199'
ap=argparse.ArgumentParser(); ap.add_argument('out'); ap.add_argument('prompt'); ap.add_argument('refs',nargs='+'); ap.add_argument('--angle',action='store_true'); ap.add_argument('--seed',type=int,default=1); ap.add_argument('--steps',type=int,default=8); ap.add_argument('--size',type=int,default=1024); a=ap.parse_args()
P={}
def n(i,t,**k): P[i]={'class_type':t,'inputs':k}
for i,r in enumerate(a.refs,1):  # (on a plain grey ground, square)
    im=Image.open(r).convert('RGBA'); s=a.size*.84/max(im.size) if im.getchannel('A').getextrema()[0]<250 else a.size/max(im.size)
    im=im.resize((round(im.width*s),round(im.height*s)),Image.LANCZOS); o=Image.new('RGBA',(a.size,a.size),(200,200,204,255)); o.alpha_composite(im,((a.size-im.width)//2,(a.size-im.height)//2)); f=f'q{os.getpid()}-{i}.png'; o.convert('RGB').save(C+'/input/'+f); n(f'im{i}','LoadImage',image=f)
R={f'image{i}':[f'im{i}',0] for i in range(1,len(a.refs)+1)}
n('u','UNETLoader',unet_name='qwen_image_edit_2511_int8_convrot.safetensors',weight_dtype='default'); n('c','CLIPLoader',clip_name='qwen_2.5_vl_7b_fp8_scaled.safetensors',type='qwen_image',device='default'); n('v','VAELoader',vae_name='qwen_image_vae.safetensors')
m=['u',0]
if a.angle: n('l1','LoraLoaderModelOnly',model=m,lora_name='qwen-image-edit-2511-multiple-angles-lora.safetensors',strength_model=1.0); m=['l1',0]
fast=a.steps<=8
if fast: n('l2','LoraLoaderModelOnly',model=m,lora_name='Qwen-Image-Edit-2511-Lightning-8steps-V1.0-bf16.safetensors',strength_model=1.0); m=['l2',0]
n('ms','ModelSamplingAuraFlow',model=m,shift=3.1); n('cn','CFGNorm',model=['ms',0],strength=1.0)
n('p','TextEncodeQwenImageEditPlus',clip=['c',0],vae=['v',0],prompt=a.prompt,**R); n('q','TextEncodeQwenImageEditPlus',clip=['c',0],vae=['v',0],prompt='',**R)
n('p2','FluxKontextMultiReferenceLatentMethod',conditioning=['p',0],reference_latents_method='index_timestep_zero'); n('q2','FluxKontextMultiReferenceLatentMethod',conditioning=['q',0],reference_latents_method='index_timestep_zero')
n('e','EmptySD3LatentImage',width=a.size,height=a.size,batch_size=1)
n('k','KSampler',model=['cn',0],seed=a.seed,steps=a.steps,cfg=1.0 if fast else 4.0,sampler_name='euler',scheduler='simple',positive=['p2',0],negative=['q2',0],latent_image=['e',0],denoise=1.0)
n('d','VAEDecode',samples=['k',0],vae=['v',0]); n('s','SaveImage',images=['d',0],filename_prefix='qwen/x')
t=time.time()
try: pid=json.load(urllib.request.urlopen(urllib.request.Request(U+'/prompt',json.dumps({'prompt':P}).encode(),{'Content-Type':'application/json'})))['prompt_id']
except urllib.error.HTTPError as e: print(e.read().decode()[:1200]); sys.exit(1)
while time.time()-t<560:
    h=json.load(urllib.request.urlopen(U+'/history/'+pid))
    if pid in h:
        for x in h[pid]['status']['messages']:
            if x[0]=='execution_error': print(x[1]['node_type'],x[1]['exception_message'][:400])
        for q in h[pid]['outputs'].get('s',{}).get('images',[]): Image.open(f"{C}/output/{q['subfolder']}/{q['filename']}").save(a.out); print(a.out,round(time.time()-t),'s')
        break
    time.sleep(2)
