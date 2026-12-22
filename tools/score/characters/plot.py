"""Plot angry and cheerful pitch paths, old against new: plot.py OUT_DIR OLD_JTALK"""
import subprocess,sys,numpy as np,parselmouth
from PIL import Image,ImageDraw
W="I saw them on the road. They are coming here tonight.";S=sys.argv[1]
im=Image.new("RGB",(1400,900),"white");d=ImageDraw.Draw(im);y0=0
for c in("guard","child"):
  for k,cols in(("angry",("#bbb","#c00")),("cheerful",("#bbb","#070"))):
    d.text((5,y0+3),c+" "+k+"  grey=previous colour=new, thickness=loudness, dashes=calm pitch",fill="black")
    for B,col in zip((sys.argv[2],"target/release/jtalk"),cols):
        subprocess.run([B,"speak",W,"--character",c,"--mood",k,"--sample-rate","16000","-o",S+"/h.wav"],check=True)
        s=parselmouth.Sound(S+"/h.wav");P=s.to_pitch_ac(.005,60,pitch_ceiling=800);I=s.to_intensity(80,.005);base=dict(guard=118,child=290)[c]
        for t,f in zip(P.xs(),P.selected_array["frequency"]):
            if f>0:
                y=y0+120-12*np.log2(f/base)*7;L=I.get_value(t);w=max(1,(L-55)/6) if L==L else 1
                d.ellipse((20+t*480-w/2,y-w/2,20+t*480+w/2,y+w/2),fill=col)
    d.line((20,y0+120,1390,y0+120),fill="#88f");y0+=225
im.save(S+"/plot.png")
