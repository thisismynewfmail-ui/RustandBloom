# the two walls face on: a box is 16 signs wide, a storey two lines
import h_geo
def face():
    h=h_geo.build(False); rom={1:'I',2:'II',3:'III',4:'IV'}; row={}
    for r,v in h_geo.ROWS.items():
        for c,f in v: row[(c,f)]=rom[r]
    road={}; bay={}
    for r,(n,v) in h_geo.ROADS.items():
        for c,f,s,b in v: road[(c,f)]=str(r)
    W=15; L=[]
    hd=lambda cols:'     '+'|'.join(f' {c}'.ljust(W) for c in cols)+'|'
    L.append(hd('ABCDEFG')+'    '+hd('GFEDCBA')); L.append('     street'.ljust(5+7*(W+1)-4)+'fire'+'        '+' fire'.ljust(7*(W+1)-5)+'street')
    for f in h_geo.FLOORS:
        out=[]
        for side,cols in (('L','ABCDEFG'),('R','GFEDCBA')):
            t=''
            for i,c in enumerate(cols):
                m=next((m for m in h.M if m['side']==side and m['f']==f and c in m['col']),None); mk=(row if side=='L' else road).get((c,f),'-')
                if f in(-35,-42,-49) and c in 'AB': s=' '+(('Monday' if side=='L' else 'Tuesday') if (c=='A')==(side=='L') and f==-42 else ('press.w' if side=='L' else 'press.e') if (c=='A')==(side=='L') and f==-35 else '')
                elif side=='L' and f in(-14,-21) and c in 'FG': s=' copyist' if f==-21 and c=='F' else ' (its stage)' if f==-14 and c=='F' else ''
                elif m and len(m['col'])==2 and side=='R': s=' - proof.a' if c=='F' else ' (the lane)'
                else: s=f" {mk} {m['id']}" if m else ''
                t+=s.ljust(W)+'|'
            out.append(f'{f:4d}|'+t)
        L.append(out[0]+'    '+out[1])
    return L
if __name__=='__main__': print('\n'.join(face()))
