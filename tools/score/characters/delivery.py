"""How far apart the moods are in pitch path, loudness and pace: delivery.py JTALK..."""
import sys,os,subprocess,tempfile,numpy as np,soundfile,parselmouth
from concurrent.futures import ThreadPoolExecutor as TP
C="guard innkeeper ogre grandmother merchant priestess child goblin".split(); MO="calm afraid angry sad cheerful".split(); D=tempfile.mkdtemp()
W=["I saw them on the road.","They are coming here tonight.","Put out the fire and wait by the old mill."]
def m(a):
    B,c,k,w=a;p=f"{D}/{c}{k}{w}{os.path.basename(B)}.wav";subprocess.run([B,"speak",W[w],"--character",c,*([] if k=="calm" else ["--mood",k]),"--sample-rate","16000","-o",p],check=True)
    x,sr=soundfile.read(p);s=parselmouth.Sound(x,sr);P=s.to_pitch_ac(.01,45,pitch_ceiling=900);f=P.selected_array["frequency"];t=P.xs();v=f>0
    st=12*np.log2(f[v]);g=t[v]/t[v][-1];I=None;n=160;e=20*np.log10(np.sqrt((x[:len(x)//n*n].reshape(-1,n)**2).mean(1))+1e-4);e=e[e>e.max()-30]
    return np.array([np.median(st),np.subtract(*np.percentile(st,[92,8])),np.median(st[g>.8])-np.median(st[g<.3]),e.std(),len(x)/sr])
for B in sys.argv[1:]:
    J=[(B,c,k,w) for c in C for k in MO for w in range(3)]
    with TP(4) as t:R=np.array(list(t.map(m,J))).reshape(8,5,3,5).mean(2)
    print(os.path.basename(B));F=R.copy();F[...,0]-=R[:,:1,0];F[...,4]/=R[:,:1,4]
    for k,r in zip(MO,F.mean(0)):print("  %-9s pitch %+5.1f st  range %4.1f  start-to-end %+5.1f st  loudness swing %.1f dB  length x%.2f"%(k,*r))
    N=F/np.array([2,4,4,1.5,.1]);d=[np.linalg.norm(N[:,a]-N[:,b],axis=1).mean() for a in range(5) for b in range(a)];print("  mood separation: mean %.2f, closest pair %.2f"%(np.mean(d),min(d)))
