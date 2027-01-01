"""feats.py PARQUET OUT.npz: MFCC (5 ms), the prompt and a running speaker number of each clip; no other column is read, the published speaker id is not kept"""
import sys,io,re,numpy as np,pyarrow.parquet as pq,soundfile as sf
from scipy.fft import dct
from concurrent.futures import ThreadPoolExecutor
SR=16000;WIN=320;HOP=80;NF=512
def mel(n=26):
    f=lambda x:2595*np.log10(1+x/700); p=700*(10**(np.linspace(f(80),f(7600),n+2)/2595)-1); b=p*NF/SR; k=np.arange(NF//2+1)
    return np.stack([np.clip(np.minimum((k-b[i])/(b[i+1]-b[i]),(b[i+2]-k)/(b[i+2]-b[i+1])),0,None) for i in range(n)])
M=mel();W=np.hamming(WIN)
def mfcc(x):
    x=np.append(x[0],x[1:]-.97*x[:-1])
    fr=np.lib.stride_tricks.sliding_window_view(x,WIN)[::HOP]*W
    P=np.abs(np.fft.rfft(fr,NF))**2; E=np.log(P@M.T+1e-9)
    C=dct(E,type=2,norm="ortho",axis=1)[:,:13]
    d=lambda c:sum(k*(np.roll(c,-k,0)-np.roll(c,k,0)) for k in(1,2,3,4))/60
    F=np.concatenate([C,d(C),d(d(C))],1); return ((F-F.mean(0))/(F.std(0)+1e-6)).astype("f2")
def one(r):
    i,a,s,v=r; s=s.strip()
    if re.search("[0-9A-Za-z\u1369-\u137c%/]",s): return None
    x,sr=sf.read(io.BytesIO(a["bytes"]),dtype="float32"); assert sr==SR
    return mfcc(x),s,v,i
if __name__=="__main__":
    t=pq.read_table(sys.argv[1],columns=["audio","sentence","speaker_id"]); v=t["speaker_id"].to_pylist(); num={x:i for i,x in enumerate(dict.fromkeys(v))}
    R=list(zip(range(len(v)),t["audio"].to_pylist(),t["sentence"].to_pylist(),[num[x] for x in v]))
    with ThreadPoolExecutor(4) as ex: O=[o for o in ex.map(one,R) if o]
    np.savez(sys.argv[2],F=np.concatenate([o[0] for o in O]),n=np.array([len(o[0]) for o in O]),s=np.array([o[1] for o in O]),v=np.array([o[2] for o in O]),row=np.array([o[3] for o in O]))
    print(len(R),"clips",len(O),"kept",round(sum(len(o[0]) for o in O)*HOP/SR/3600,2),"h",len(set(o[2] for o in O)),"speakers",len(set(o[1] for o in O)),"prompts")
