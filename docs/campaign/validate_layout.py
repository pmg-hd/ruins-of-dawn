"""Validate planning data. Run without optimization, Python 3.9+."""
import math,json,itertools,heapq,xml.etree.ElementTree as ET
from pathlib import Path
from validate import ok
root=Path(__file__).resolve().parent
def read(n):return json.loads((root/n).read_text(encoding='utf-8'))
def check(d):
    r=d['rooms'];g=d['requires'];aw=d['awards'];n=d['id']
    assert set(r)>=set('ABCDEFGHJKLMNO')
    assert len(d['routeChoices'])>=2 and len(d['returns'])>=2
    assert d['tallGrass'] and d['shortGrass'] and d['habitats']
    assert all(k in r for k in d['tallGrass']+d['shortGrass']+d['habitats'])
    assert len({''.join(sorted(s)) for s in d['links']})==len(d['links'])
    assert set(d['lanes'])==set(d['links'])
    assert all(x in aw.values() for k in g.values() for y in k.split('/') for x in y.split('+'))
    def dist(a,b):return math.hypot(r[a]['x']-r[b]['x'],r[a]['y']-r[b]['y'])
    spacing=min(dist(a,b) for a,b in itertools.combinations(r,2))
    # The paper surveys have a standard grid and a projected length target.
    # Shipped plans are checked against the playable checkpoint footprints.
    survey=d.get('survey')
    if survey:
        assert survey['source']=='checkpoints' and survey['axes']=='x, -z, y'
        assert sorted(survey['order'])==sorted(r)
        assert survey['radius']>0
        if 'halfHeight' in survey:
            # The controller uses axis-aligned checkpoint boxes. Two floors
            # may share a projection only if their trigger volumes are disjoint.
            assert survey['halfHeight']>0
            extent=dict(x=survey['radius'],y=survey['radius'],z=survey['halfHeight'])
            for a,b in itertools.combinations(r,2):
                assert any(abs(r[a][k]-r[b][k])>2*h for k,h in extent.items()),(n,a,b)
        else:
            assert spacing>=2*survey['radius']
        assert d['review']['gate_test'] and d['review']['test']
        for (a,b),lane in d['lanes'].items():
            assert lane['planM']==round(dist(a,b)) and lane['deltaZ']==r[b]['z']-r[a]['z']
    else:
        assert spacing>=80
    assert max(v['z'] for v in r.values())-min(v['z'] for v in r.values())>=24
    def grant(k,f):
        if k in aw and ok(g.get(k),f):return f|{aw[k]}
        return f
    route=d['routeNodes']
    assert route[0]=='A' and route[-1]=='H'
    length=0;f=frozenset()
    for a,b in zip(route,route[1:]):
        f=grant(a,f)
        key=a+b if a+b in d['links'] else b+a
        assert key in d['links'] and ok(g.get(key),f)
        length+=dist(a,b)
    assert aw['H'] in grant('H',f)
    assert round(length)==d['referencePlanMetres']
    if not survey: assert length>=1500
    # Independent least-cost search including deferred actions.
    counter=itertools.count()
    heap=[(0,next(counter),'A',frozenset())];visited=set()
    while heap:
        cost,_,at,f=heapq.heappop(heap)
        if (at,f) in visited:continue
        visited.add((at,f))
        if at=='H' and aw['H'] in f:break
        more=grant(at,f)
        if more!=f:heapq.heappush(heap,(cost,next(counter),at,more))
        for l in d['links']:
            if at in l and ok(g.get(l),f):
                other=l.replace(at,'')
                heapq.heappush(heap,(cost+dist(at,other),next(counter),other,f))
    else:raise ValueError(n)
    assert abs(cost-length)<.01
    assert len(d['secrets'])==(3 if n=='02' else 2)
    doc=(root/'levels'/f'{n}.md').read_text(encoding='utf-8')
    assert all(t['name'] in doc and t['brief'] in doc for t in r.values())
    for s in ['','-detail','-section']+(['-fork'] if n in ('02','03') else []):
        ET.parse(root/'maps'/f'{n}{s}.svg')
        assert f'../maps/{n}{s}.svg' in doc
    print(n,len(r),'sectors',round(length),'projected m, reference solution checked')
if __name__=='__main__':
    assert __debug__
    w=read('world-map.json')
    assert w['localMap']==False and w['worldSelectorOnly']
    data=read('campaign.json')
    for d in data:check(d)
    assert sum(len(d['rooms']) for d in data)==145
