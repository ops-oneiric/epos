"""Simulates the drip (springs as in DropletField.swift) and renders 8 frames
to motion.png, using shade.py. Run from this folder: python3 -I motion.py"""
import math, importlib.util, sys
from PIL import Image

# reuse render without running its main renders
src=open('shade.py').read().split('# typing state')[0]
ns={}; exec(src,ns); render=ns['render']
class Sp:
    def __init__(s,resp,damp): w=2*math.pi/resp; s.k=w*w; s.c=2*damp*w
jelly=Sp(.55,.5); drop=Sp(.68,.52); fizz=Sp(.32,.55)
inp=[196,150,344,184,34]
hang=[196,150+92+34,44,74,22]; out=[196,420,344,220,34]
bud=[196,150+92+16,26,26,13]
blobs={'out':dict(x=bud[:],v=[0]*5,t=hang,sp=fizz,nxt=(out,drop,0.2),e=1.0,g=0.6)}
for i,dx in enumerate([-14,16]):
    blobs[f't{i}']=dict(x=[196+dx,258,8,8,4],v=[0]*5,t=[196+dx*.6,272,18,18,9],sp=fizz,nxt=([196+dx*2,420-66,4,4,2],jelly,0.28+0.06*i),e=0,g=0)
T=0; frames=[]; dt=1/120
shots=[0.05,0.15,0.25,0.35,0.45,0.6,0.8,1.1]
while T<1.15:
    for b in blobs.values():
        if b['nxt'] and T>=b['nxt'][2]: b['t'],b['sp']=b['nxt'][0],b['nxt'][1]; b['nxt']=None; b['e']=min(1.4,b['e']+.6)
        for _ in range(2):
            h=dt/2
            for i in range(5):
                b['v'][i]+=(-b['sp'].k*(b['x'][i]-b['t'][i])-b['sp'].c*b['v'][i])*h; b['x'][i]+=b['v'][i]*h
        b['e']*=math.exp(-dt/1.3); b['g']*=math.exp(-dt/0.9)
    T+=dt
    if shots and T>=shots[0]:
        shots.pop(0)
        shapes=[(196,150,172,92,34,1.5,0.15,1.0)]
        for n,b in blobs.items():
            x,v=b['x'],b['v']; hw,hh=x[2]/2,x[3]/2
            sp=max(math.hypot(v[0],v[1]),1); e=min(sp/1700,.32); fx,fy=abs(v[0])/sp,abs(v[1])/sp
            hw*=1+e*(fx-.6*fy); hh*=1+e*(fy-.6*fx)
            sc=min(1,min(hw,hh)/22)
            shapes.append((x[0],x[1],max(hw,.5),max(hh,.5),max(x[4],0),(1.5+6*b['e'])*sc,b['g'],4.0+len(shapes)))
        f=f'm{len(frames)}.png'; render(shapes,T,f); frames.append(f)
ims=[Image.open(f).resize((197,300)) for f in frames]
o=Image.new('RGB',(197*4+30,600+10),'#ccc')
for i,im in enumerate(ims): o.paste(im,((i%4)*207,(i//4)*310))
o.save('motion.png')
