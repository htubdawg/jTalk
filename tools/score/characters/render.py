"""Render every character in every mood and noise: render.py OUT"""
import sys,subprocess,json,os,re
from concurrent.futures import ThreadPoolExecutor as TP
import numpy as np, soundfile, pyloudnorm
out=sys.argv[1]; os.makedirs(out,exist_ok=True); B="target/release/jtalk"
C="guard innkeeper ogre grandmother merchant priestess child goblin".split()
MO={"calm":0,"afraid":0,"angry":1,"sad":-3,"cheerful":0}
W="I saw them on the road. They are coming here tonight."
N=[l.split("  ")[0] for l in subprocess.run([B,"noise","--list"],capture_output=True,text=True).stdout.splitlines()]
jobs=[(f"{c}-{m}",["speak",W,"--character",c]+([] if m=="calm" else ["--mood",m]),d,1) for c in C for m,d in MO.items()]
jobs+=[(f"{c}-{n}",["noise",n,"--character",c],0,0) for c in C for n in N]
def r(j):
    n,a,d,_=j;p=f"{out}/{n}.wav"; subprocess.run([B,*a,"--oversample","-o",p],check=True)
    x,sr=soundfile.read(p); y=np.r_[x,np.zeros(max(0,int(.5*sr)-len(x)))]
    g=min(10**((-20+d-pyloudnorm.Meter(sr).integrated_loudness(y))/20),.95/abs(x).max()); soundfile.write(p,x*g,sr,subtype="PCM_16")
    # loudest-frame autocorrelation pitch and span, for a sanity check
    f=[]
    for i in range(0,len(x)-2400,1200):
        w=x[i:i+2400]
        if w.std()<.02: continue
        q=np.correlate(w,w,"full")[2399:]; lo=sr//1100; k=lo+q[lo:900].argmax()
        if q[k]>.4*q[0]: f.append(sr/k)
    return n,len(x)/sr,(min(f),max(f)) if f else (0,0)
with TP(4) as e: R=list(e.map(r,jobs))
for n,l,(a,b) in R:
    if n.split("-")[0] in("guard","ogre","child"): print(f"{n:16}{l:.2f}s {a:4.0f}-{b:4.0f} Hz")
json.dump({j[0]:W for j in jobs if j[3]},open(out+"/text.json","w"))
