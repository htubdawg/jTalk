"""How much each mood changes the sound of the voice itself: tone.py JTALK..."""
import sys,subprocess,tempfile,os,numpy as np,soundfile,parselmouth
from concurrent.futures import ThreadPoolExecutor as TP
C="guard innkeeper ogre grandmother merchant priestess child goblin".split(); MO="calm afraid angry sad cheerful".split()
W="I saw them on the road. They are coming here tonight. Put out the fire and wait by the old mill."
D=tempfile.mkdtemp()
def m(a):
    B,c,k=a;p=f"{D}/{c}{k}{os.path.basename(B)}.wav"
    subprocess.run([B,"speak",W,"--character",c,*([] if k=="calm" else ["--mood",k]),"--sample-rate","16000","--oversample","-o",p],check=True)
    x,sr=soundfile.read(p);n=512;f=np.lib.stride_tricks.sliding_window_view(x,n)[::160];e=(f**2).mean(1);f=f[e>e.max()*.01]
    z=(abs(np.fft.rfft(f*np.hanning(n)))**2);q=np.fft.rfftfreq(n,1/sr);ed=100*2**(np.arange(19)/3)
    L=10*np.log10(np.array([z[:,(q>=a)&(q<b)].mean() for a,b in zip(ed[2:-1],ed[3:])])+1e-12);L-=L.mean()
    s=parselmouth.Sound(x,sr);P=s.to_pitch_ac(.01,45,pitch_ceiling=700).selected_array["frequency"];P=P[P>0]
    h=s.to_harmonicity_cc(.01,45).values;return L,np.median(P),h[h>-100].mean(),len(x)/sr
for B in sys.argv[1:]:
    with TP(4) as t:R=list(t.map(m,[(B,c,k) for c in C for k in MO]))
    print(os.path.basename(B));T=[]
    for i in range(8):
        r=R[5*i:5*i+5];T.append([(np.sqrt(((q[0]-r[0][0])**2).mean()),12*np.log2(q[1]/r[0][1]),q[2]-r[0][2],q[3]/r[0][3]) for q in r[1:]])
    T=np.array(T)
    for c,r in zip(C,T): print("   ",c.ljust(12),r[:,0].round(1),r[:,1].round(1))
    for j,k in enumerate(MO[1:]): print("  %-9s tone change %.1f dB (worst %.1f) | pitch %+.1f st | noise %+.1f dB | length x%.2f"%(k,T[:,j,0].mean(),T[:,j,0].max(),*T[:,j,1:].mean(0)))
    X=[np.sqrt(((R[5*a][0]-R[5*b][0])**2).mean()) for a in range(8) for b in range(a)];print("  different characters, tone apart: %.1f dB (closest %.1f)"%(np.mean(X),min(X)))
