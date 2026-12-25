"""blender -b -P view.py -- FILE.glb OUT.png : front, 45, left, back; vertex colour with a soft key, then plain clay"""
import bpy,sys,math,os
from mathutils import Vector
f,out=sys.argv[sys.argv.index('--')+1:][:2]
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=f)
sc=bpy.context.scene; obs=[o for o in sc.objects if o.type=='MESH']; print('tris',sum(len(o.data.polygons) for o in obs),[a.name for a in obs[0].data.color_attributes])
pts=[o.matrix_world@Vector(c) for o in obs for c in o.bound_box]; lo=[min(p[i] for p in pts) for i in range(3)]; hi=[max(p[i] for p in pts) for i in range(3)]; print('box',lo,hi)
c=Vector([(a+b)/2 for a,b in zip(lo,hi)]); s=max(b-a for a,b in zip(lo,hi))
def mat(col):
    m=bpy.data.materials.new('m'); m.use_nodes=True; n=m.node_tree.nodes; l=m.node_tree.links; b=n['Principled BSDF']; b.inputs['Roughness'].default_value=1
    if 'Specular IOR Level' in b.inputs: b.inputs['Specular IOR Level'].default_value=0
    if col and obs[0].data.color_attributes: a=n.new('ShaderNodeVertexColor'); a.layer_name=obs[0].data.color_attributes[0].name; l.new(a.outputs[0],b.inputs['Base Color'])
    else: b.inputs['Base Color'].default_value=(.55,.55,.58,1)
    return m
sc.render.engine='CYCLES'; sc.cycles.samples=16; sc.cycles.device='GPU'
p=bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type='CUDA'; p.get_devices(); [setattr(d,'use',True) for d in p.devices]
sc.render.resolution_x=sc.render.resolution_y=520; w=bpy.data.worlds.new('w'); sc.world=w; w.use_nodes=True; w.node_tree.nodes['Background'].inputs[0].default_value=(.35,.36,.42,1)
sc.view_settings.view_transform='Standard'
cam=bpy.data.objects.new('c',bpy.data.cameras.new('c')); sc.collection.objects.link(cam); sc.camera=cam; cam.data.type='ORTHO'; cam.data.ortho_scale=s*1.08
sun=bpy.data.objects.new('s',bpy.data.lights.new('s','SUN')); sun.data.energy=2.6; sc.collection.objects.link(sun)
i=0; d=out+'.d'; os.makedirs(d,exist_ok=True)
for col in (True,False):
    m=mat(col)
    for o in obs: o.data.materials.clear(); o.data.materials.append(m)
    for az in (0,45,90,180):
        a=math.radians(az); v=Vector((math.sin(a),-math.cos(a),0)); cam.location=c+v*4*s; cam.rotation_euler=(-v).to_track_quat('-Z','Y').to_euler()
        k=Vector((math.sin(a-.7),-math.cos(a-.7),.9)); sun.rotation_euler=(-k).to_track_quat('-Z','Y').to_euler()
        sc.render.filepath=f'{d}/{i}.png'; bpy.ops.render.render(write_still=True); i+=1
os.system(f'montage {d}/[0-7].png -tile 4x2 -geometry +2+2 {out}; rm -r {d}')
