"""pca.py: 384 principal components of the states of the first shards (states: as in shard.py, before the projection)"""
import numpy as np
X=np.load("enc_w2vb.npz")["X"][:,3].reshape(-1,3072).astype("f4"); mu=X.mean(0);sd=X.std(0)+1e-3; Z=(X-mu)/sd; w,v=np.linalg.eigh(Z.T@Z/len(Z)); P=v[:,::-1][:,:384]/np.sqrt(w[::-1][:384]); print("variance kept",round(w[::-1][:384].sum()/w.sum(),3)); np.savez("pca.npz",mu=mu,sd=sd,P=P.astype("f4"))
