"""gen.py NAME front.png [left.png] [--seed N] [--res 1024] [--fov F] : a ComfyUI prompt (Pixal3D, multi-view with a left view) -> out/NAME.glb"""
import sys,json,time,urllib.request,os,shutil
from PIL import Image
import argparse
G=os.path.dirname(os.path.abspath(__file__)); C=G+'/ComfyUI'
ap=argparse.ArgumentParser(); ap.add_argument('name'); ap.add_argument('views',nargs='+'); ap.add_argument('--seed',type=int,default=42); ap.add_argument('--res',type=int,default=1024)
ap.add_argument('--fov',type=float,default=22); ap.add_argument('--rot',type=float,default=0); ap.add_argument('--tris',type=int,default=200000); ap.add_argument('--fill',type=float,default=20.0); ap.add_argument('--trellis',action='store_true'); a=ap.parse_args()
def prep(p,out,rot=0,ref=None):
    im=Image.open(p).convert('RGBA')
    if rot: im=im.rotate(rot,Image.BICUBIC,expand=True); im=im.crop(im.getchannel('A').getbbox())
    s=1024/1.1/(ref or max(im.size)); im=im.resize((round(im.width*s),round(im.height*s)),Image.LANCZOS)
    o=Image.new('RGBA',(1024,1024),(0,0,0,255)); o.alpha_composite(im,((1024-im.width)//2,(1024-im.height)//2)); o.convert('RGB').save(C+'/input/'+out)
os.makedirs(C+'/input',exist_ok=True); os.makedirs(G+'/out',exist_ok=True)
P={}
RM={'resolution':640,'sign_mode':'solid','sign_mode.fill':a.fill,'sign_mode.qef':False,'band':1.0,'project_back':0.0}
def n(i,t,**k): P[i]={'class_type':t,'inputs':k}; return i
names=['front','left','back','right']; mv=len(a.views)>1
for v,p in zip(names,a.views): prep(p,f'{a.name}-{v}.png',a.rot if v=='left' else 0); n('img_'+v,'LoadImage',image=f'{a.name}-{v}.png')
n('clip','CLIPVisionLoader',clip_name='dino_v3_L_naf_fp32.safetensors')
n('unet','UNETLoader',unet_name='trellis_2_int8_convrot.safetensors' if a.trellis else 'pixal3d_multiview_int8_convrot.safetensors' if mv else 'pixal3d_int8_convrot.safetensors',weight_dtype='default')
n('svae','VAELoader',vae_name='trellis_2_shape_vae_bf16.safetensors'); n('tvae','VAELoader',vae_name='trellis_2_texture_vae_bf16.safetensors')
if mv: n('cond','Pixal3DMultiViewConditioning',clip_vision_model=['clip',0],fov=a.fov,**{v:['img_'+v,0] for v,_ in zip(names,a.views)})
elif a.trellis: n('cond','Trellis2Conditioning',clip_vision_model=['clip',0],image=['img_front',0])
else: n('cond','Pixal3DConditioning',clip_vision_model=['clip',0],image=['img_front',0],camera_angle_x=a.fov)
W=json.load(open(G+'/nodes.json')) if os.path.exists(G+'/nodes.json') else None
def ks(i,model,pos,neg,lat,seed,steps,cfg,sch): n(i,'KSampler',model=model,seed=seed,steps=steps,cfg=cfg,sampler_name='euler',scheduler=sch,positive=pos,negative=neg,latent_image=lat,denoise=1.0)
n('ov1','CFGOverride',model=['unet',0],cfg=1.0,start_percent=.667,end_percent=1.0); n('rs1','RescaleCFG',model=['ov1',0],multiplier=.7); n('ms','ModelSamplingSD3',model=['rs1',0],shift=5.0)
n('lat','EmptyTrellis2LatentStructure',batch_size=1); ks('k1',['ms',0],['cond',0],['cond',1],['lat',0],a.seed,12,7.5,'normal')
n('vs','VaeDecodeStructureTrellis2',samples=['k1',0],vae=['svae',0],resolution='32')
n('sh','Trellis2ShapeStage',positive=['cond',0],negative=['cond',1],voxel=['vs',0])
n('ov2','CFGOverride',model=['unet',0],cfg=1.0,start_percent=.769,end_percent=1.0); n('rs2','RescaleCFG',model=['ov2',0],multiplier=.5)
ks('k2',['rs2',0],['sh',0],['sh',1],['sh',2],a.seed,20,7.5,'normal')
n('up','Trellis2UpsampleStage',positive=['sh',0],negative=['sh',1],shape_latent=['k2',0],vae=['svae',0],target_resolution=str(a.res))
ks('k3',['rs2',0],['up',0],['up',1],['up',2],a.seed,12,7.5,'simple')
n('ds','VaeDecodeShapeTrellis',samples=['k3',0],vae=['svae',0])
n('tx','Trellis2TextureStage',positive=['up',0],negative=['up',1],shape_latent=['k3',0])
ks('k4',['unet',0],['tx',0],['tx',1],['tx',2],a.seed+1,12,1.0,'normal')
n('dt','VaeDecodeTextureTrellis',samples=['k4',0],vae=['tvae',0],shape_subdivides=['ds',1])
n('rm','RemeshMesh',mesh=['ds',0],**RM)
n('dec','DecimateMesh',mesh=['rm',0],target_face_count=a.tris,placement_mode='midpoint'); n('sm','MeshSmoothNormals',mesh=['dec',0],crease_angle=180.0)
n('pm','PaintMesh',mesh=['sm',0],voxel_colors=['dt',0]); n('f3','MeshToFile3D',mesh=['pm',0]); n('save','SaveGLB',mesh=['pm',0],filename_prefix='3d/'+a.name)
U='http://127.0.0.1:8199'
def get(p): return json.load(urllib.request.urlopen(U+p))
info=get('/object_info')
for i,x in list(P.items()):  # (drop what a node does not take, say what it wants)
    d=info[x['class_type']]['input']; ok={**d.get('required',{}),**d.get('optional',{})}
    for k in list(x['inputs']):
        if k not in ok and '.' not in k: print('no input',x['class_type'],k,'has',list(ok)); del x['inputs'][k]
    for k,s in d.get('required',{}).items():
        if k not in x['inputs']:
            dv=s[1].get('default') if len(s)>1 and isinstance(s[1],dict) else None
            if dv is None and isinstance(s[0],list): dv=s[0][0]
            print('default',x['class_type'],k,dv); x['inputs'][k]=dv
t=time.time()
try: r=json.load(urllib.request.urlopen(urllib.request.Request(U+'/prompt',json.dumps({'prompt':P}).encode(),{'Content-Type':'application/json'})))
except urllib.error.HTTPError as e: print(e.read().decode()[:3000]); sys.exit(1)
pid=r['prompt_id']
while time.time()-t<560:
    h=get('/history/'+pid)
    if pid in h:
        s=h[pid]['status']; print(s['status_str'],round(time.time()-t),'s'); 
        for m in s['messages']:
            if m[0]=='execution_error': print(m[1]['node_type'],m[1]['exception_message'])
        for o in h[pid]['outputs'].values():
            for v in o.values():
                for q in v if isinstance(v,list) else []:
                    if isinstance(q,dict) and q.get('filename','').endswith('.glb'): shutil.copy(f"{C}/output/{q['subfolder']}/{q['filename']}",f'{G}/out/{a.name}.glb'); print('out/'+a.name+'.glb')
        break
    time.sleep(2)
