"""What Whisper hears: hear.py RENDERED SHARD SHARDS (run 4 shards at once)"""
import sys,json,soundfile
from scipy.signal import resample_poly
from faster_whisper import WhisperModel
d,k,n=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); T=json.load(open(d+"/text.json"))
m=WhisperModel("base.en",device="cpu",compute_type="int8",cpu_threads=1)
for f in sorted(T)[k::n]:
    x,_=soundfile.read(f"{d}/{f}.wav",dtype="float32")
    print(f"{f:18}| {T[f]}\n{'':18}> "+" ".join(s.text.strip() for s in m.transcribe(resample_poly(x,1,3),condition_on_previous_text=False)[0]),flush=True)
