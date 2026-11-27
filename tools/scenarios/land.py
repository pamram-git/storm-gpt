"""Land/sea test on the coastline of the application (app/ui/src/land.json), for scenario generators."""
import json, os
_polys=[]
for f in json.load(open(os.path.join(os.path.dirname(__file__), '..', '..', 'app', 'ui', 'src', 'land.json'), encoding='utf-8'))['features']:
    g=f['geometry']; rings=[g['coordinates']] if g['type']=='Polygon' else g['coordinates']
    for poly in rings:
        r=poly[0]; xs=[p[0] for p in r]; ys=[p[1] for p in r]
        _polys.append((min(xs),max(xs),min(ys),max(ys),r))
def is_land(lat,lon):
    inside=False
    for x0,x1,y0,y1,r in _polys:
        if not(x0<=lon<=x1 and y0<=lat<=y1): continue
        c=False; n=len(r)
        for i in range(n):
            xa,ya=r[i]; xb,yb=r[i-1]
            if (ya>lat)!=(yb>lat) and lon < (xb-xa)*(lat-ya)/(yb-ya)+xa: c=not c
        if c: return True
    return False
