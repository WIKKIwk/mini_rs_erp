from pathlib import Path
import json, gzip, subprocess
d=Path(__file__).resolve().parent
m=json.loads((d.parent/'models/production.checkpoint.json').read_text())
names={a['path'] for x in m['refs'] for a in x['locations'] if a['repo']=='ERP'}|{x['location']['path'] for x in m['tests'] if x['location']['repo']=='ERP'}
rev='0003235af4b9e2707efc8d616ae77167cc4dbecd'
names.update(subprocess.check_output(['git','ls-tree','-r','--name-only',rev,'--','src/http/router/mobile','src/http/router/mobile.rs']).decode().splitlines())
texts={}
proc=subprocess.Popen(['git','cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
for path in sorted(names):
    proc.stdin.write((rev+':'+path+'\n').encode());proc.stdin.flush()
    n=int(proc.stdout.readline().split()[-1]); raw=proc.stdout.read(n)
    assert len(raw)==n and proc.stdout.read(1)==b'\n'
    texts[path]=raw.decode()
proc.stdin.close(); assert proc.wait()==0
with gzip.open(d/'erp.json.gz','xt',encoding='utf-8',compresslevel=1) as out: json.dump(texts,out,ensure_ascii=False)
print(len(texts))
