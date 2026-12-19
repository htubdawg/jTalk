"""Speech 'musicality' measures, phonemizer-free.
music.py DIR  -> DIR/{0..11}.wav (jTalk) ; reference from target/research/ref/line{i}.wav
Per line: syllable peak loudness spread (dB, std), final-syllable drop (last peak minus line mean, dB),
offset (ms from last peak to -25 dB), pitch range (st, 5-95%), final fall (st, last 0.35 s of voicing)."""
import sys, numpy as np, parselmouth, scipy.signal as sg
def measure(path):
    s=parselmouth.Sound(path); it=s.to_intensity(time_step=0.005, minimum_pitch=100)
    t=it.xs(); v=it.values[0]
    p=s.to_pitch(time_step=0.005,pitch_floor=50); pt=p.xs(); f=p.selected_array['frequency']
    voiced=np.interp(t,pt,f)>0
    vs=np.where(voiced,v,np.nan)
    peaks,_=sg.find_peaks(np.nan_to_num(vs,nan=0),prominence=3,distance=18)
    pk=v[peaks]
    vf=f[f>0]; st=12*np.log2(vf/np.median(vf))
    last=pt[f>0][-1]; tail=(pt>last-0.5)&(f>0)
    fall=12*np.log2(np.median(f[tail][-6:])/np.max(f[tail]))
    # offset time from last peak to 25 dB below it
    lp=peaks[-1]; after=np.where(v[lp:]<v[lp]-25)[0]; off=(after[0]*0.005*1000) if len(after) else np.nan
    return dict(n=len(pk), spread=np.std(pk), drop=pk[-1]-np.mean(pk[:-1]), offset=off,
                range=np.percentile(st,95)-np.percentile(st,5), fall=fall)
if __name__=="__main__":
    rows={}
    for name,fmt in (("reference","target/research/ref/line{}.wav"),("jtalk",sys.argv[1]+"/{}.wav")):
        r=[measure(fmt.format(i)) for i in range(12)]
        rows[name]={k:np.nanmean([x[k] for x in r]) for k in r[0]}
        if len(sys.argv)>2: 
            for i,x in enumerate(r): print(name,i,{k:round(float(v),1) for k,v in x.items()})
    for k in rows["reference"]: print(f"{k:8}", *(f"{rows[n][k]:7.1f}" for n in rows))
