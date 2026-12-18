#!/usr/bin/env python3
"""What an ordinary turn (one model call) costs in this machine's real sessions, by the size of
the context it was sent: token counts only, read from the session logs' usage records."""
import glob, json, os, statistics, sys, time
PR={"claude-fable-5-2":(6.72,33.6,0.168,8.4),"claude-opus-5-5":(3.36,16.8,0.168,4.2)}
root=os.path.expanduser("~/.pi/agent/sessions")
since=time.time()-float(sys.argv[1] if len(sys.argv)>1 else 7)*86400
rows=[]
files=[f for f in glob.glob(root+"/**/*.jsonl",recursive=True) if os.path.getmtime(f)>since]
for f in files:
    prev_at=None
    try:
        for line in open(f,errors="replace"):
            if '"role":"assistant"' not in line: continue
            try: e=json.loads(line)
            except Exception: continue
            m=e.get("message") or {}
            if m.get("role")!="assistant": continue
            u=m.get("usage") or {}
            model=m.get("model")
            if model not in PR: continue
            if m.get("stopReason") in ("error","aborted"): continue
            p=u.get("input",0)+u.get("cacheRead",0)+u.get("cacheWrite",0)
            if p==0: continue
            fr,out,rd,wr=PR[model]
            usd=(u.get("input",0)*fr+u.get("output",0)*out+u.get("cacheRead",0)*rd+u.get("cacheWrite",0)*wr)/1e6
            usd_h=(u.get("input",0)*fr+u.get("output",0)*out+u.get("cacheRead",0)*rd+(u.get("cacheWrite",0)-u.get("cacheWrite1h",0))*wr+u.get("cacheWrite1h",0)*2*fr)/1e6
            rows.append((model,p,u.get("input",0),u.get("cacheRead",0),u.get("cacheWrite",0),u.get("output",0),usd,usd_h,u.get("cacheWrite1h",0)))
    except OSError: pass
print("files",len(files),"calls",len(rows))
def med(x): return statistics.median(x) if x else 0
for model in PR:
    for name,lo,hi in (("40k",30e3,60e3),("150k",120e3,180e3),("300k",250e3,350e3),("all",0,1e9)):
        r=[x for x in rows if x[0]==model and lo<=x[1]<hi]
        if not r: continue
        hit=[x for x in r if x[3]>=0.8*x[1]]
        miss=[x for x in r if x[3]<0.5*x[1]]
        print(f"{model} {name}: calls {len(r)}  warm(read>=80%) {len(hit)}  miss(read<50%) {len(miss)} ({100*len(miss)/len(r):.1f}%)")
        print(f"   warm call: median write {med([x[4] for x in hit]):.0f} out {med([x[5] for x in hit]):.0f} fresh {med([x[2] for x in hit]):.0f}  usd median {med([x[6] for x in hit]):.4f} mean {statistics.mean([x[6] for x in hit]) if hit else 0:.4f}  mean at 1h write rate {statistics.mean([x[7] for x in hit]) if hit else 0:.4f}")
        print(f"   every call: usd mean {statistics.mean([x[6] for x in r]):.4f} median {med([x[6] for x in r]):.4f}; mean write {statistics.mean([x[4] for x in r]):.0f} mean out {statistics.mean([x[5] for x in r]):.0f}; share of writes at 1h {sum(x[8] for x in r)/max(1,sum(x[4] for x in r)):.2f}")
