"""Run with Python 3 from the extracted folder. Abstract progression only."""
import json,itertools,pathlib
def ok(expr,flags):
    return not expr or any(set(group.split('+'))<=flags for group in expr.split('/'))
def check(d):
    rooms=d['rooms']
    flags=d['awards']
    gates=d['requires']
    assert set(gates)<=set(d['links'])|set(rooms)
    axes = 'xyz' if 'halfHeight' in d.get('survey', {}) else 'xy'
    assert len({tuple(r[k] for k in axes) for r in rooms.values()})==len(rooms)
    start=('A',frozenset())
    seen={start}
    todo=[start]
    wins=set()
    while todo:
        at,f=todo.pop()
        if at=='H' and flags['H'] in f:
            wins.add(f)
        moves=[]
        if at in flags and ok(gates.get(at),f):
            moves.append((at,f|{flags[at]}))
        for link in d['links']:
            if at in link and ok(gates.get(link),f):
                moves.append((link.replace(at,''),f))
        for m in moves:
            if m not in seen:
                todo.append(m)
                seen.add(m)
    assert wins and frozenset(flags.values()) in wins
    assert set(a for a,f in seen)==set(rooms)
    # All links are reversible once unlocked. Every reachable state can return to A.
    for a,f in seen:
        reachable={a}
        for _ in rooms:
            for link in d['links']:
                if set(link)&reachable and ok(gates.get(link),f):
                    reachable.update(link)
        assert 'A' in reachable
    assert all(d['final_relic']['flag'] in f for f in wins)
    if d['id']=='02':
        assert all('boss_and_trabuco' in f for a,f in seen if a=='H')
        assert any(a=='I' and 'boss_and_trabuco' not in f for a,f in seen)
    if d['id']=='10':
        wards={'mill','root','fan'}
        assert all(len(f&wards)>=2 for f in wins)
        assert all(any(f&wards==set(p) for f in wins) for p in itertools.combinations(wards,2))
    print(d['id'],len(seen),'states checked,',len(wins),'winning flag sets')
if __name__=='__main__':
    data=json.loads(pathlib.Path(__file__).with_name('campaign.json').read_text(encoding='utf-8'))
    assert len(data)==10
    for d in data: check(d)
