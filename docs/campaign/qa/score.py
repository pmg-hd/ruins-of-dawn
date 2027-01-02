"""Run python qa/score.py qa/Playtest.csv. Human pacing screen only."""
import csv,sys,statistics,collections,math
from pathlib import Path
def score(path):
    groups=collections.defaultdict(list)
    for r in csv.DictReader(open(path,encoding='utf-8-sig')):
        if r['eligible_blind']!='1':continue
        groups[r['level'],r['build'],r['platform']].append(r)
    if not groups: print('UNTESTED / no blind sessions recorded')
    for key,runs in groups.items():
        assert all(key) and all(r['tester'] for r in runs)
        assert len({r['tester'] for r in runs})==len(runs),'Repeat tester'
        times=[];combat=[];passed=0
        for r in runs:
            assert r['completed'] in ('1','0')
            if r['completed']=='0':continue
            raw,paused,extra,fight=map(float,[r[x] for x in ('gross_s','excluded_s','optional_s','incidental_fight_s')])
            assert all(math.isfinite(x) and x>=0 for x in (raw,paused,extra,fight))
            active=raw-paused-extra
            assert active>0 and fight<=active
            times.append(active/60);combat.append(fight/active)
            passed+=all(r[k]=='1' for k in ('unassisted','explained','recall'))
        n=len(runs)
        if len(times)<2:print(key,'UNTESTED / insufficient clears',len(times),n);continue
        q=statistics.quantiles(times,n=4,method='inclusive')[0]
        med=statistics.median(times)
        rate=statistics.median(combat)
        verdict='REVIEW'
        if n>=5 and 25<=med<=60 and q>=25 and min(times)>=20 and passed/n>=.8 and rate<.05 and len(times)==n:
            verdict='PACING SCREEN PASSED / manual gates pending'
        print(key,verdict,'n',n,'clears',len(times),'Q1',round(q,2),'median',round(med,2),'min',round(min(times),2),'joint success',passed,'combat %',round(100*rate,1))
if __name__=='__main__':score(Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).with_name('Playtest.csv'))
