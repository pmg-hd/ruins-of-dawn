"""Reference state and catalog checks. No game runtime required."""
import json,re
from pathlib import Path
base=Path(__file__).parent
def read(name): return json.loads((base/(name+'.json')).read_text(encoding='utf-8'))
world=read('world-map')
levels=read('campaign')
entries=world['destinations']
catalogs=[read('locales/'+lang) for lang in world['languages']]
assert world['languages']==['en','es-419','es-AR']
assert world['initialDestination']=='00'
assert world['unlockEvent']=='prologue.completed'
assert world['afterUnlock']=='all_including_prologue'
ids={'00'}|{l['id'] for l in levels}
assert len(entries)==len(ids)==11 and {d['id'] for d in entries}==ids
for lang in catalogs:
 assert lang.keys()==catalogs[0].keys()
 for key,s in lang.items():
  assert s.strip()
  tokens=lambda text:sorted(re.findall(r'\{[^}]+\}',text))
  assert tokens(s)==tokens(catalogs[0][key])
 for d in entries:
  for key in ('titleKey','regionKey','teaserKey'):assert lang[d[key]]
  if d['id']!='00':assert lang[d['relicKey']]
for level in levels:
 d=next(e for e in entries if e['id']==level['id'])
 assert d==level['destination']
 assert catalogs[0][d['titleKey']]==level['title']
 assert d['proposedSunIds']==[s['id'] for s in level['secrets']]
def available(events):
 return {d['id'] for d in entries if set(d['requires'])<=events and d['revisitable']}
assert not available(set())
assert available({world['unlockEvent']})==ids
for origin in ids:
 for target in available({world['unlockEvent']}):
  assert origin in ids and target in ids
print(len(ids),'destinations unlocked, including prologue;',len(catalogs[0]),'matching starter keys per locale')
