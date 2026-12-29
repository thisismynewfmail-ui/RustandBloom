import json,sys
t=json.load(open('/tmp/claude-0/s/988394540130/scratchpad/metro/design/h_table.json'))
want=set(sys.argv[1:])
houses=t if 'stations' not in t else {'x':t}
for h,v in houses.items():
    if not isinstance(v,dict) or 'stations' not in v: continue
    print('=====',h)
    for s in v['stations']:
        if s.get('id') in want or s.get('make') in want: print(json.dumps(s))
    for w in v['ways']:
        a=str(w.get('a','')); b=str(w.get('b',''))
        if any(a.split('.')[0]==x.split('.')[0] and (a==x or a.startswith(x+'.')) or b==x or b.startswith(x+'.') for x in want): print('  way',json.dumps(w))
