import json,math
P='docs/research/awaken-cines/ru-zero-circle/sheet.json'; s=json.load(open(P))
lerp=lambda a,b,t:a+(b-a)*t
def ss(t): t=min(1,max(0,t)); return t*t*(3-2*t)
def pose(f):
    # the arm: a held coil to f8, once round by f34 (slow in, slow out), a settle
    u=ss((f-7)/27); side=36+4*ss(f/7)-364*u
    a=math.radians(side); down=max(0,math.cos(a)); left=max(0,-math.sin(a))      # 1 = the arm hangs / lies across her
    rise=ss((f-9)/12); toes=ss((f-14)/8)*(1-ss((f-26)/9))
    flex=6+46*down*(1-0.75*rise)+30*left*(1-ss((f-20)/6)); 
    tw=22*math.sin(a)*-1
    th=lerp(56,6,rise)-3*toes; sh=lerp(94,10,rise)-6*toes
    return {'upper-arm-r':[flex,0,side],'lower-arm-r':[4,0,0],'hand-r':[-84,0,0],
      'pelvis':[lerp(15,0,rise)-4*toes,tw*0.7,0],'chest':[lerp(6,0,rise)-8*toes,tw*0.7,0],'spine':[0,0,0],
      'head':[lerp(-6,-2,rise)-8*toes,-tw*0.6,0],'neck':[0,0,0],
      'upper-arm-l':[lerp(18,6,rise)-26*toes,0,lerp(46,24,rise)+18*toes],'lower-arm-l':[14,0,0],
      'thigh-r':[th,0,lerp(20,7,rise)],'shin-r':[sh,0,0],'thigh-l':[th-8*(1-rise)-6*rise,0,lerp(20,7,rise)],'shin-l':[sh-2,0,0],
      'root':{'u':lerp(-.32,-.01,rise)+.07*toes,'yaw':0}}
r=lambda v:{k:round(x,3) for k,x in v.items()} if isinstance(v,dict) else [round(x,2) for x in v]
fs=[0,4,8]+list(range(9,36))+[38,42,48]
s['keys']=[{'f':f,**({'from':'enter'} if f==0 else {}),'set':{k:r(v) for k,v in pose(f).items()}} for f in fs]
json.dump(s,open(P,'w'),indent=1)
