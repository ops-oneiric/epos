"""Numpy port of apps/ios/Epos/Design/Droplets.metal, for tuning the liquid look
without a Mac. Writes typing.png, drip.png and rest.png to the current folder:
    python3 -I design/liquid/shade.py
Keep its constants in step with the shader."""
import numpy as np, sys
from PIL import Image
S=2; W,H=393,600
y,x=np.mgrid[0:H*S,0:W*S].astype(np.float32)/S
def rr(px,py,c,h,r):
    qx=np.abs(px-c[0])-h[0]+r; qy=np.abs(py-c[1])-h[1]+r
    return np.hypot(np.maximum(qx,0),np.maximum(qy,0))+np.minimum(np.maximum(qx,qy),0)-r
def smin(a,b,k):
    h=np.maximum(k-np.abs(a-b),0)/k; return np.minimum(a,b)-h*h*k*0.25
def scene(px,py,shapes,k,t):
    d=np.full(px.shape,1e5,np.float32); gw=np.zeros_like(d); gs=np.full_like(d,1e-4)
    for (cx,cy,hw,hh,r,wob,glow,seed) in shapes:
        r=min(r,hw,hh)
        wx=np.sin(py*0.021+t*1.3+seed)+0.5*np.sin(py*0.047-t*1.9+seed*1.7)
        wy=np.cos(px*0.019-t*1.1+seed*0.7)+0.5*np.cos(px*0.043+t*1.7+seed*2.3)
        di=rr(px+wx*wob,py+wy*wob,(cx,cy),(hw,hh),r); d=smin(d,di,k)
        wt=np.exp(-np.maximum(di,0)/26); gw+=wt*glow; gs+=wt
    return d,gw/gs
def render(shapes,t,out,k=40):
    fill=np.array([0xF3,0xF4,0xF7])/255; shade=np.array([0xE6,0xE8,0xEE])/255
    ta=np.array([0x7F,0xA7,0xFF])/255; tb=np.array([0xB8,0xA2,0xFF])/255
    d,glow=scene(x,y,shapes,k,t)
    tint=ta[None,None]*(1-(x/W)[...,None])+tb[None,None]*(x/W)[...,None]
    sd,_=scene(x,y-8,shapes,k,t)
    sha=0.075*(1-np.clip((sd+8)/34,0,1)**2*(3-2*np.clip((sd+8)/34,0,1)))
    halo=glow*0.42*np.exp(-np.maximum(d,0)/16)
    a=np.clip(0.5-d,0,1)
    gx=scene(x+1.5,y,shapes,k,t)[0]-d; gy=scene(x,y+1.5,shapes,k,t)[0]-d
    n=np.hypot(gx,gy)+1e-5; gx/=n; gy/=n
    ins=-d
    ss=lambda e0,e1,v: (lambda u: u*u*(3-2*u))(np.clip((v-e0)/(e1-e0),0,1))
    rim=1-ss(0,20,ins); dome=ss(0,64,ins); facing=gx*-0.55+gy*-0.83
    base=shade*(1-dome[...,None])+fill*dome[...,None]
    mx=lambda c,t2,w: c*(1-w[...,None])+t2*w[...,None]
    col=mx(base,tint,rim**1.4*(0.34+0.5*glow))
    col=mx(col,tint*0.85,rim**1.2*ss(0.0,1,-facing)*(0.22+0.25*glow))
    spec=rim**2.5*ss(0.5,1,facing)
    col=mx(col,np.ones(3),np.clip(spec*0.95,0,1))
    col=mx(col,np.ones(3),ss(1.6,0,ins)*0.7)
    bg=np.ones((H*S,W*S,3))
    outside=bg*(1-sha[...,None])*(1-halo[...,None])+tint*halo[...,None]
    img=col*a[...,None]+outside*(1-a[...,None])
    Image.fromarray((np.clip(img,0,1)*255).astype(np.uint8)).save(out)
# typing state: input excited, bubbles; drip in progress
inp=(196,150,172,92,34,1.5+6*0.6,0.55,1.0)
bubbles=[(120,262,8,8,8,0,0.2,2.0),(250,40,7,7,7,0,0.2,3.0)]
render([inp]+bubbles,0.8,'typing.png')
drip=[(196,150,172,92,34,1.5,0.2,1.0),(196,262,20,44,20,1.0,0.6,4.0),(182,250,8,8,8,0,0.6,5),(212,256,7,7,7,0,0.6,6)]
render(drip,1.2,'drip.png')
rest=[(196,150,172,80,34,1.5,0,1.0),(196,380,172,110,34,1.5,0,4.0)]
render(rest,2.0,'rest.png')
