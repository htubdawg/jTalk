"""Speaker-model likeness of each mood to the calm voice: speaker.py JTALK...

$JTALK_SPEAKER_MODEL is the ONNX file (see docs/handoff.md).
"""
import subprocess,sys,os,itertools,numpy as np,soundfile,onnxruntime as ort,kaldi_native_fbank as K,tempfile
from concurrent.futures import ThreadPoolExecutor as TP
from scipy.signal import resample_poly
o=ort.SessionOptions();o.intra_op_num_threads=1
M=ort.InferenceSession(os.environ["JTALK_SPEAKER_MODEL"],o,providers=["CPUExecutionProvider"])
C="guard innkeeper ogre grandmother merchant priestess child goblin".split(); MO="calm afraid angry sad cheerful".split()
W="I saw them on the road. They are coming here tonight. Put out the fire and wait by the old mill."
D=tempfile.mkdtemp()
def emb(args):
    p=f"{D}/{abs(hash(tuple(args)))}.wav"; subprocess.run([BIN,"speak",W,*args,"--sample-rate","16000","--oversample","-o",p],check=True)
    x,_=soundfile.read(p,dtype="float32"); os.remove(p)
    op=K.FbankOptions();op.frame_opts.dither=0;op.frame_opts.samp_freq=16000;op.mel_opts.num_bins=80;op.frame_opts.window_type="hamming"
    f=K.OnlineFbank(op);f.accept_waveform(16000,(x*32768).tolist());f.input_finished()
    a=np.stack([f.get_frame(i) for i in range(f.num_frames_ready)]);a-=a.mean(0)
    e=M.run(None,{M.get_inputs()[0].name:a[None].astype("f")})[0][0];return e/np.linalg.norm(e)
def allE(): 
    J=[["--character",c]+([] if m=="calm" else ["--mood",m]) for c in C for m in MO]
    with TP(4) as t: return np.stack(list(t.map(emb,J))).reshape(8,5,-1)
if __name__=="__main__":
  for BIN in sys.argv[1:]:
    E=allE(); print(BIN.split("/")[-1],"similarity to own calm voice"); print(" "*12,*["%9s"%m for m in MO[1:]],"   nearest is self")
    cent=E[:,0]
    for i,c in enumerate(C):
        s=E[i,1:]@cent.T; print("%12s"%c,*["%9.2f"%v for v in s[:,i]],"  ",[C[k] for k in s.argmax(1)])
    X=E[:,0]@E[:,0].T; print("different people, calm: mean %.2f max %.2f"%(X[np.triu_indices(8,1)].mean(),X[np.triu_indices(8,1)].max()),"| mood means",(np.einsum('imk,ik->im',E[:,1:],cent)).mean(0).round(2))
