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
        if 'landings' in survey:
            # The legacy port has several save indices per district and
            # off-centre triggers. Keep their native, unprojected coordinates.
            assert survey['landingAxes']=='x, y, z'
            boxes=[]
            for i,cp in enumerate(survey['landings']):
                assert cp['room'] in r and len(cp['feet'])==3
                assert all(math.isfinite(k) for k in cp['feet'])
                if i==0:
                    assert cp['room']=='A' and not {'lo','hi'} & cp.keys()
                    continue
                assert len(cp['lo'])==len(cp['hi'])==3
                assert all(math.isfinite(k) for k in cp['lo']+cp['hi'])
                assert all(lo<p<hi for lo,p,hi in zip(cp['lo'],cp['feet'],cp['hi'])),(n,i)
                for j,old in enumerate(boxes,1):
                    assert any(cp['hi'][k]<old['lo'][k] or cp['lo'][k]>old['hi'][k]
                               for k in range(3)),(n,j,i)
                boxes.append(cp)
            # Stacked floors may share a projection.
            assert len(boxes)>=6 and (spacing>0 or len({tuple(v[k] for k in 'xyz') for v in r.values()})==len(r))
        else:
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
            assert lane['planM']==round(dist(a,b)) and math.isclose(lane['deltaZ'],r[b]['z']-r[a]['z'],abs_tol=1e-6)
    else:
        assert spacing>=80
    height=max(v['z'] for v in r.values())-min(v['z'] for v in r.values())
    if survey and 'landings' in survey:
        # Measured dive to basket. The original paper span is taller
        # than the entire playable port.
        # The trails between the rooms may dip a little below them.
        assert height+2>=max(cp['feet'][1] for cp in survey['landings'])-min(cp['feet'][1] for cp in survey['landings'])
    else:
        assert height>=24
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
    assert len(d['secrets'])=={'02':3,'09':4}.get(n,2)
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
