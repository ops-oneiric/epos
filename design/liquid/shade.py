"""Numpy port of apps/ios/Epos/Design/Droplets.metal, for tuning the bubble look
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
        r=min(max(r,min(hw,hh)*0.45),hw,hh)
        wx=np.sin(py*0.021+t*1.3+seed)+0.5*np.sin(py*0.047-t*1.9+seed*1.7)
        wy=np.cos(px*0.019-t*1.1+seed*0.7)+0.5*np.cos(px*0.043+t*1.7+seed*2.3)
        di=rr(px+wx*wob,py+wy*wob,(cx,cy),(hw,hh),r); d=smin(d,di,k)
        wt=np.exp(-np.maximum(di,0)/26); gw+=wt*glow; gs+=wt
    return d,gw/gs
def render(shapes,t,out,k=14):
    fill=np.array([0xF3,0xF4,0xF7])/255; shade=np.array([0xE6,0xE8,0xEE])/255
    ta=np.array([0x7F,0xA7,0xFF])/255; tb=np.array([0xB8,0xA2,0xFF])/255
    film=np.array([0xFF,0xB8,0xD9])/255
    d,glow=scene(x,y,shapes,k,t)
    u=(x/W)[...,None]
    tint=ta[None,None]*(1-u)+tb[None,None]*u
    sd,_=scene(x,y-5,shapes,k,t)
    ss=lambda e0,e1,v: (lambda q: q*q*(3-2*q))(np.clip((v-e0)/(e1-e0),0,1))
    sha=0.06*(1-ss(-6,18,sd))
    halo=glow*0.25*np.exp(-np.maximum(d,0)/10)
    a=np.clip(0.5-d,0,1)
    gx=scene(x+1.5,y,shapes,k,t)[0]-d; gy=scene(x,y+1.5,shapes,k,t)[0]-d
    n=np.hypot(gx,gy)+1e-5; gx/=n; gy/=n
    ins=-d
    facing=gx*-0.55+gy*-0.83          # towards the light (upper left)
    side=gx*0.83+gy*-0.55             # along the edge, for the film's hue
    mx=lambda c,t2,w: c*(1-w[...,None])+t2*w[...,None]
    # Clear centre: barely darker than the canvas, a touch deeper low down.
    clear=np.array([0.988,0.99,0.997])
    base=mx(clear,shade,(1-ss(0,34,ins))**1.5*0.55)
    # Thin film at the rim: hue drifts around the edge (blue, violet, pink).
    hue=0.5+0.5*np.sin(side*2.2+facing*1.3+t*0.4)
    filmc=mx(tint,film,hue*0.55)
    rim=1-ss(0,9,ins)
    col=mx(base,filmc,rim**1.6*(0.55+0.3*glow))
    # Crescent highlight inside the upper-left edge, and a faint glint opposite.
    band=ss(3,6,ins)*(1-ss(12,22,ins))
    col=mx(col,np.ones(3),np.clip(band*ss(0.5,0.93,facing)*0.95,0,1))
    glint=ss(1.5,3.5,ins)*(1-ss(5,8,ins))*ss(0.8,0.99,-facing)
    col=mx(col,np.ones(3),glint*0.45)
    # Hairline edge.
    col=mx(col,tint*0.6+0.4,ss(1.2,0,ins)*0.8)
    bg=np.ones((H*S,W*S,3))
    outside=bg*(1-sha[...,None])*(1-halo[...,None])+tint*halo[...,None]
    img=col*a[...,None]+outside*(1-a[...,None])
    Image.fromarray((np.clip(img,0,1)*255).astype(np.uint8)).save(out)
# typing state: input excited, bubbles; drip in progress
inp=(196,150,172,92,34,0.3+1.6*0.6,0.55,1.0)
bubbles=[(120,262,8,8,8,0,0.2,2.0),(250,40,7,7,7,0,0.2,3.0)]
render([inp]+bubbles,0.8,'typing.png')
drip=[(196,150,172,92,34,0.3,0.2,1.0),(196,258,22,22,22,0.3,0.6,4.0),(182,250,8,8,8,0,0.6,5),(212,256,7,7,7,0,0.6,6)]
render(drip,1.2,'drip.png')
rest=[(196,150,172,80,34,0.3,0,1.0),(196,380,172,110,34,0.3,0,4.0)]
render(rest,2.0,'rest.png')
