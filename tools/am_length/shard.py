"""shard.py NAME: aligned consonants of one shard as rows and w2v-BERT states (after layer 16; preceding vowel, consonant, following vowel) in 384 principal components -> out/NAME.npz"""
import sys,io,os,time,pickle,subprocess,numpy as np,torch,pyarrow.parquet as pq,soundfile as sf
from transformers import Wav2Vec2BertModel,AutoFeatureExtractor
name=sys.argv[1]; pj=np.load("pca.npz"); torch.set_grad_enabled(False); t0=time.time()
O=pickle.load(open(f"ali_{name}.pkl","rb")); a=pq.read_table(f"audio/{name}.parquet",columns=["audio"])["audio"]
fe=AutoFeatureExtractor.from_pretrained("enc/w2vb"); m=Wav2Vec2BertModel.from_pretrained("enc/w2vb",dtype=torch.float16); m.encoder.layers=m.encoder.layers[:16]; m=m.to("mps").eval()
wav=lambda i:sf.read(io.BytesIO(a[O[i]["row"]].as_py()["bytes"]),dtype="float32")[0]
W=[];I=[];CL=[];D=[];PD=[];ND=[];C=[];WN=[];F=[]
ids=sorted(range(len(O)),key=lambda i:O[i]["words"][-1][1][-1][4] if O[i]["words"] else 0)
for q in range(0,len(ids),6):
    B=ids[q:q+6]; xs=[wav(i) for i in B]; z=fe(xs,sampling_rate=16000,return_tensors="pt",padding=True)
    H=m(z["input_features"].to("mps",torch.float16),attention_mask=z["attention_mask"].to("mps"),output_hidden_states=True).hidden_states[16].float().cpu().numpy()
    G=[]
    for k,i in enumerate(B):
        h=H[k]; n=min(len(h),int(np.ceil(len(xs[k])/320)))
        def c(s,e): u=min(n-1,int(round(s/4))); return h[u:max(u+1,min(n,int(round(e/4))))].mean(0)
        for wi,(w,seg) in enumerate(O[i]["words"]):
            for j,(l,kd,p,s,e) in enumerate(seg):
                if kd!="c" or l==0 or p=="h": continue
                pd=seg[j-1][4]-seg[j-1][3] if j else 0; nd=seg[j+1][4]-seg[j+1][3] if j+1<len(seg) else 0
                G.append(np.concatenate([c(s-max(pd,1),s),c(s,e),c(e,e+max(nd,1))])); W.append(w);I.append(l);CL.append(i);WN.append(wi);D.append(e-s);PD.append(pd);ND.append(nd);C.append(p)
    if G: F.append((((np.stack(G)-pj["mu"])/pj["sd"])@pj["P"]).astype("f2"))
os.makedirs("out",exist_ok=True)
np.savez(f"out/{name}.npz",F=np.concatenate(F),w=np.array(W),i=np.array(I,"i1"),clip=np.array(CL,"i4"),wi=np.array(WN,"i2"),d=np.array(D,"i2"),pd=np.array(PD,"i2"),nd=np.array(ND,"i2"),c=np.array(C),spk=np.array([O[i]["spk"][1] for i in CL],"i4"),score=np.array([O[i]["score"] for i in CL],"f4"))
print(name,len(O),"clips",len(W),"consonants",round(time.time()-t0),"s",flush=True)
