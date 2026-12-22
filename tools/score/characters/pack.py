"""Build the soundboard page: pack.py RENDERED PAGE [REAL_WILHELM.wav]

The page's "The real one" button needs audio/real.wav, which is not in the repo.
"""
import sys,os,shutil,json,re,subprocess,soundfile,numpy as np
src,page=sys.argv[1:3]; os.makedirs(page+"/audio",exist_ok=True)
if len(sys.argv)>3: shutil.copy(sys.argv[3],page+"/audio/real.wav")
C="guard innkeeper ogre grandmother merchant priestess child goblin".split()
M="calm afraid angry sad cheerful".split()
N=[l.split("  ") for l in subprocess.run(["target/release/jtalk","noise","--list"],capture_output=True,text=True).stdout.splitlines()]
T={}
for c in C:
    parts=[];at=0;T[c]={}
    for k in M+[n for n,_ in N]:
        x,sr=soundfile.read(f"{src}/{c}-{k}.wav",dtype="int16"); T[c][k]=[at,len(x)]; at+=len(x); parts.append(x)
    soundfile.write(f"{page}/audio/{c}.wav",np.concatenate(parts),sr,subtype="PCM_16")
html=open(os.path.dirname(os.path.abspath(__file__))+"/board.html").read().replace("/*T*/",json.dumps(T,separators=(",",":"))).replace("/*N*/",json.dumps(N,ensure_ascii=False))
open(page+"/index.html","w").write(html)
