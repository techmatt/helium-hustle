import json,sys,collections
for path in sys.argv[1:]:
    L=P=E=0; built=collections.Counter(); left=collections.Counter(); n=0
    for line in open(path):
        r=json.loads(line)
        for f in r['career']['falls'][1:]:
            s=f['ship_funding']; n+=1
            E+=float(s['earned']); P+=float(s['paid'].get('credits',0))
            for k,v in s['left'].items(): L+=float(v); left[k]+=float(v)
            for k,v in s['built'].items(): built[k]+=v
    print(path, 'tls',n,'earned/tl %.0f shipcred/tl %.0f left/tl %.0f (%.0f%%)'%(E/n,P/n,L/n,100*L/P), dict(built), {k:round(v/n) for k,v in left.items()})
