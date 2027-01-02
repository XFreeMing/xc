"""一字成军 · 四键答题器 v1.0 / mm.  Run with Python 3.12 + requirements.txt.
XY is the user view. +Y points to the USB connector, +Z towards the keycaps.
Edit the parameters below and rebuild. STEP is in assembly coordinates.
STLs are translated / flipped onto their intended print surfaces.
"""
from pathlib import Path
from itertools import combinations
from math import pi
import json, sys
import numpy as np
import trimesh
from OCP.gp import gp_Pnt,gp_Vec,gp_Trsf,gp_Ax1,gp_Dir
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox,BRepPrimAPI_MakeCylinder,BRepPrimAPI_MakePrism
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakePolygon,BRepBuilderAPI_MakeFace,BRepBuilderAPI_Transform)
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut,BRepAlgoAPI_Fuse,BRepAlgoAPI_Common
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet,BRepFilletAPI_MakeChamfer
from OCP.BRepBndLib import BRepBndLib
from OCP.Bnd import Bnd_Box
from OCP.TopExp import TopExp_Explorer
from OCP.TopAbs import TopAbs_SOLID,TopAbs_EDGE,TopAbs_REVERSED,TopAbs_FACE
from OCP.TopoDS import TopoDS
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.BRepMesh import BRepMesh_IncrementalMesh
from OCP.BRep import BRep_Tool
from OCP.TopLoc import TopLoc_Location
from OCP.STEPControl import STEPControl_Writer,STEPControl_AsIs
from OCP.IFSelect import IFSelect_RetDone
from OCP.Message import Message
for p in Message.DefaultMessenger_s().Printers():
    Message.DefaultMessenger_s().RemovePrinter(p)
    break
OUT=Path(__file__).resolve().parents[1]
for d in ('STL','STEP'):(OUT/d).mkdir(exist_ok=True)
PITCH = 19.05
HOLE = 14.10                  # change after testing the gauge
TOP, THICK = 18.2, 1.5
EDGE = TOP-THICK
POCKET_W,POCKET_L = 4.55,3.65
BED = TOP-7.8                 # sensor rear face, before any shims
CARRIER = BED-1.4
RIM = BED+1.2
PEG_R = 1.35
LANYARD_D = 4.6
USB_W,USB_H = 11.0,5.4
USB_Z = 6.0
BOARD_BASE = 3.0
TAPE = 0.4                    # compressed double sided insulating tape
PCB_W,PCB_L=17.78,20.955
D=PITCH/2
KEYS=[(-D,D),(D,D),(-D,-D),(D,-D)]
def iterate(s,t):
    exp=TopExp_Explorer(s,t)
    while exp.More():
        yield exp.Current()
        exp.Next()
def bbox(s):
    b=Bnd_Box(); BRepBndLib.AddOptimal_s(s,b)
    return np.round([*b.CornerMin().Coord(),*b.CornerMax().Coord()],6)
def volume(s):
    p=GProp_GProps();BRepGProp.VolumeProperties_s(s,p);return p.Mass()
def clean(op):
    op.SimplifyResult(True, True)
    return op.Shape()
def add(s,*others):
    for other in others:s=clean(BRepAlgoAPI_Fuse(s,other))
    return s
def cut(s,*others):
    for other in others:s=clean(BRepAlgoAPI_Cut(s,other))
    return s
def move(s,x=0,y=0,z=0):
    t=gp_Trsf();t.SetTranslation(gp_Vec(x,y,z));return BRepBuilderAPI_Transform(s,t,True).Shape()
def rotate(s,axis=(1,0,0),angle=180):
    t=gp_Trsf();t.SetRotation(gp_Ax1(gp_Pnt(),gp_Dir(*axis)),angle*pi/180)
    return BRepBuilderAPI_Transform(s,t,True).Shape()
def edgeop(s,r,select,ch=False):
    f=(BRepFilletAPI_MakeChamfer if ch else BRepFilletAPI_MakeFillet)(s)
    known=[]
    for raw in iterate(s,TopAbs_EDGE):
        if any(q.IsSame(raw) for q in known):continue
        if select(*bbox(raw)):
            known.append(raw);f.Add(r,TopoDS.Edge(raw))
    assert known, 'no edges selected'
    f.Build()
    if not f.IsDone(): raise ValueError(f'edge r={r}')
    return f.Shape()
def bevel(s,z,w):
    return edgeop(s,w,lambda a,b,c,d,e,f: abs(c-z)+abs(f-z)<1e-4,True)
def box(x,y,z,w,l,h,r=0):
    s=BRepPrimAPI_MakeBox(gp_Pnt(x-w/2,y-l/2,z),w,l,h).Shape()
    if r:s=edgeop(s,r,lambda a,b,c,d,e,f: f-c>h-.001)
    return s
def tube(x,y,z,r,h):
    return move(BRepPrimAPI_MakeCylinder(r,h).Shape(),x,y,z)
def prism(points,vec):
    p=BRepBuilderAPI_MakePolygon()
    for q in points:p.Add(gp_Pnt(*q))
    p.Close()
    return BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(p.Wire()).Face(),gp_Vec(*vec)).Shape()
def poly(x,y,z,pts,h):
    return prism([(x+a,y+b,z) for a,b in pts],(0,0,h))
def across(x,y,z,w,depth,h,r):
    return move(rotate(box(0,0,0,w,h,depth,r),angle=-90),x,y,z)
def tab(sgn,inner,top,bottom,width,t,play,hook):
    # Ramps on both sides. Print from the face down, 45 degree outward growth.
    x=inner-play
    pts=[(x-t,top+.2),(x,top+.2),(x,bottom+2*hook+.72),
         (x+hook,bottom+hook+.72),(x+hook,bottom+hook+.30),
         (x-.3,bottom),(x-t,bottom)]
    return prism([(sgn*a,-width/2,b) for a,b in pts],(0,width,0))
def port(s,y):
    # Leave 1.10 mm of wall at the shell's upper side, with relief for boot.
    return cut(s,across(0,y-3.4,USB_Z,USB_W,4.4,USB_H,1.05),
               across(0,y-.90,USB_Z,15.6,1.4,8.2,1.55))
def board_support(s,front):
    # front = y of OUTER USB face. Four insulated mounting pads clear all edge pads.
    a=front-2.20
    for k in (-1,1):
        for off in (8.60,16.35):
            s=add(s,box(4.2*k,a-off,1.6,4.2,4.0,BOARD_BASE-TAPE-1.6,.6))
        for off in (3.4,17.4):
            s=add(s,box(k*(PCB_W/2+.28+.58),a-off,1.6,1.16,2.5,2.9,.3))
        s=add(s,box(k*5,a-PCB_L-.30-.65,1.6,2.6,1.30,2.9,.32))
    return port(s,front)
def bore(x,y,h):
    cyl=tube(x,y,-.5,LANYARD_D/2,h+1)
    return cyl
def shell():
    b=bevel(box(0,0,0,46,46,EDGE,6.4),0,1.05)
    b=bevel(b,EDGE,.36)
    loop=bevel(bevel(box(-22.65,22.65,0,10.9,10.9,7.0,5.2),0,.8),7.0,.7)
    b=add(b,loop)
    b=cut(b,box(0,0,1.8,42,42,EDGE,4.4),bore(-23.25,23.25,7))
    b=edgeop(b,.44,lambda a,y,c,d,e,f: abs(a+23.25+LANYARD_D/2)<.01 and abs(f-c)<1e-4,True)
    b=board_support(b,23)
    for k in (-1,1):
        for j in (-1,1):
            b=add(b,box(18.8*k,14*j,1.6,5,5.6,CARRIER-1.6,1.05),
                    box(13.4*k,19.2*j,1.6,4,4.2,CARRIER-1.6,.7))
        b=cut(b,box(22*k,0,5.65,4,7.8,1.93,.2))
    b=add(b,tube(0,-4.2,1.6,2.15,CARRIER-1.6))
    # Front grip flutes recessed in the wall, flat bridge under 2 mm each.
    for i in range(-3,4):
        h=5.6-abs(i)*.68
        b=cut(b,across(i*2.55,-23.1,8.3,1.42,.68,h,.69))
    return b
def carrier():
    b=box(0,0,CARRIER,41.42,41.42,RIM-CARRIER,4.28)
    for k in (-1,1):
        b=cut(b,box(k*20.4,0,CARRIER-.2,6.7,9.6,3.3,1.0),
               box(k*D,0,CARRIER-.2,10.8,10,3.3,1.6),
               box(0,k*11.6,CARRIER-.2,4.4,11.6,3.3,1.8))
        for j in (-1,1):
            x,y=D*k,D*j
            for dx in (-5.08,5.08):b=cut(b,tube(x+dx,y,CARRIER-.3,PEG_R,3.5))
            # Closed stop on the side without leads, open towards centre.
            b=cut(b,box(x,y-j*(5.5-POCKET_L)/2,BED,POCKET_W,5.5,1.65,.22))
            # relief to route capacitor and solder tails on the underside
            b=cut(b,box(x,j*16.5,CARRIER-.1,10.9,5.65,3.1,1.25))
    # bridge the channel from each pocket into its wiring window
    for x,y in KEYS:b=cut(b,box(x,(1 if y>0 else -1)*5.4,BED,POCKET_W,2.5,1.65))
    return b
def aperture(x,y,z,size,h):
    a=size/2;c=.2
    return poly(x,y,z,[(-a+c,-a),(a-c,-a),(a,-a+c),(a,a-c),(a-c,a),(-a+c,a),(-a,a-c),(-a,-a+c)],h)
# Recessed block letters on the visible face. Short bridges close the recesses.
def mark(char,x,y,z,scale=1):
    paths={
    'A': [[(0,0),(.82,3),(1.61,3),(2.43,0),(1.8,0),(1.62,.68),(.81,.68),(.63,0)],
          [(.935,1.23),(1.495,1.23),(1.215,2.36)]],
    'B': [[(0,0),(0,3),(1.7,3),(2.14,2.58),(2.14,1.86),(1.86,1.55),(2.23,1.19),(2.23,.47),(1.76,0)],
          [(.58,.55),(1.49,.55),(1.65,.71),(1.65,1.11),(1.48,1.27),(.58,1.27)],
          [(.58,1.81),(1.4,1.81),(1.56,1.97),(1.56,2.29),(1.4,2.45),(.58,2.45)]],
    'C': [[(.5,0),(0,.52),(0,2.48),(.5,3),(2.10,3),(2.10,2.40),(.8,2.40),(.63,2.22),(.63,.78),(.8,.6),(2.10,.6),(2.10,0)]],
    'D': [[(0,0),(0,3),(1.55,3),(2.24,2.32),(2.24,.68),(1.55,0)],
          [(.6,.57),(1.31,.57),(1.64,.9),(1.64,2.1),(1.31,2.43),(.6,2.43)]]}[char]
    def shape(p):return poly(x,y,z,[((a-1.13)*scale,(b-1.5)*scale) for a,b in p],.55)
    return cut(shape(paths[0]),*(shape(i) for i in paths[1:]))
def chevron(x,y,z):
    return poly(x,y,z,[(-2.9,1.0),(0,-.26),(2.9,1),(2.9,.04),(0,-1.26),(-2.9,.04)],.56)
def lid(blue=False,hole=HOLE):
    b=bevel(bevel(box(0,0,EDGE,46,46,THICK,6.4),TOP,.44),EDGE,.27)
    for (x,y),letter in zip(KEYS,'ABCD'):
        b=cut(b,aperture(x,y,EDGE-.1,hole,THICK+.2),mark(letter,20.48*(1 if x>0 else -1),y,TOP-.4,.94))
    for k in (-1,1):
        b=add(b,tab(k,21,EDGE,5.35,6.8,1.4,.27,.78))
    # Four quadrant lips register the shell and keep the sensor plate captive.
    lips=cut(box(0,0,RIM+.15,41.34,41.34,EDGE-RIM,4.24),
             box(0,0,RIM,38,38,EDGE-RIM+.2,2.57),
             box(0,0,RIM,23,46,EDGE-RIM+.2),
             box(0,0,RIM,46,23,EDGE-RIM+.2))
    b=add(b,lips,box(0,0,RIM+.15,3.65,3.65,EDGE-RIM,.65))
    for ymark in ((-19.82,-21.30) if blue else (-20.5,)):
        b=cut(b,chevron(0,ymark,TOP-.4))
    # two shallow raised-free USB orientation strokes
    b=cut(b,box(0,20.47,TOP-.4,6.4,1.06,.55,.5))
    return b
def rx_base():
    b=bevel(bevel(box(0,0,0,25.8,25.5,10.6,4),0,.90),10.6,.28)
    b=cut(b,box(0,0,1.8,21.8,21.5,9.5,2))
    b=board_support(b,12.75)
    for k in (-1,1):
        b=cut(b,box(11.95*k,0,3.0,4.0,6.3,1.61,.24))
    return b
def rx_lid():
    b=bevel(bevel(box(0,0,10.6,25.8,25.5,1.5,4),12.1,.44),10.6,.22)
    for k in (-1,1):
        b=add(b,tab(k,10.90,10.6,2.78,5.4,1.00,.20,.51))
        for j in (-1,1):
            b=add(b,box(9.86*k,j*6.38,7.7,1.46,4.8,3.1,.43))
    b=cut(b,tube(-5.715,8.645,10.1,1.15,3))
    # Radio bars and recessed registration mark. Round opening gives access to reset.
    for i,l in enumerate((3.4,6.1,8.8)):
        b=cut(b,box(-3+i*3,-1.4,11.68,1.7,l,.60,.8))
    b=cut(b,box(0,-8.4,11.7,7.2,1.0,.6,.47))
    return b
def gauge():
    b=box(0,0,0,60,23,THICK,3.9)
    b=add(b,box(-33.1,0,0,11.4,10.7,7,4.4))
    b=cut(b,bore(-33.65,0,7.0))
    b=edgeop(b,.44,lambda a,y,c,d,e,f: abs(a+33.65+LANYARD_D/2)<.01 and abs(f-c)<1e-4,True)
    for i,x in enumerate((-19.05,0,19.05)):
        b=cut(b,aperture(x,1,-.1,14+.1*i,THICK+.2))
        for n in range(i+1):
            b=cut(b,tube(x+(n-i/2)*2.8,-8.6,-.1,.87,THICK+.2))
    return b
def shims(h):
    # A single large strip cuts into 5 shims. Final 4.0 x 3.0 mm each.
    return box(0,0,0,20,3,h)
def mesh(s):
    BRepMesh_IncrementalMesh(s,.018,False,.12,False)
    verts,faces=[],[]
    for q in iterate(s,TopAbs_FACE):
        f=TopoDS.Face(q);loc=TopLoc_Location()
        m=BRep_Tool.Triangulation_s(f,loc)
        offset=len(verts)-1
        verts.extend(m.Node(i).Transformed(loc.Transformation()).Coord() for i in range(1,m.NbNodes()+1))
        for i in range(1,m.NbTriangles()+1):
            tri=m.Triangle(i).Get()
            faces.append([offset+k for k in (tri[::-1] if f.Orientation()==TopAbs_REVERSED else tri)])
    return trimesh.Trimesh(vertices=np.array(verts,dtype=np.float32),faces=faces,process=True)
def step(name,ss):
    w=STEPControl_Writer()
    for s in ss:assert w.Transfer(s,STEPControl_AsIs)==IFSelect_RetDone
    assert w.Write(str(OUT/'STEP'/(name+'.step')))==IFSelect_RetDone
def check_fit(label,parts,witnesses):
    for (a,s),(b,t) in combinations(parts.items(),2):
        v=volume(BRepAlgoAPI_Common(s,t).Shape())
        print(label,a,b,'intersection mm3',round(v,5))
        assert abs(v)<.00001
    for a,s in parts.items():
        for b,t in witnesses:
            v=volume(BRepAlgoAPI_Common(s,t).Shape())
            if abs(v)>.00001:raise ValueError((label,a,b,v))
def xiao(y):
    y0=y-2.20
    return [('PCB',box(0,y0-PCB_L/2,BOARD_BASE,PCB_W,PCB_L,1.6,1.905)),
            ('USB',box(0,y0+1.53-7.3/2,BOARD_BASE+1.25,9,7.3,3.56,.35)),
            ('boot-envelope',across(0,y0+1.53,USB_Z,14.6,5.6,7.25,1.3)),
            ('shield',box(0,y0-12.25,BOARD_BASE+1.6,12.6,10.7,2.7,.2))]
def switch_witness():
    f=[]
    for n,(x,y) in enumerate(KEYS):
        for i in (-1,1):f.append(('location pin',tube(x+5.08*i,y,TOP-7.85,.85,2.86)))
        f.extend([('switch '+str(n),aperture(x,y,TOP-5.05,13.99,5.05)),
                  ('upper flange',box(x,y,TOP,15.4,15.1,3,.34)),
                  ('1U key envelope',box(x,y,TOP+.1,18.5,18.5,11.0,.75)),
                  ('LPG',box(x,y,BED,4.10,3.25,1.62)),
                  ('LPG legs',box(x,y-(1 if y>0 else -1)*4.4,BED+.5,3.1,6,.5))])
    return f
PARTS={'01_试孔板':gauge,'02_接收器底壳':rx_base,'03_接收器上盖':rx_lid,
       '11_答题器底壳':shell,'12_霍尔托板':carrier,'13_红队单纹面板':lid,'14_蓝队双纹面板':lambda:lid(True),
       '21_调高条02':lambda:shims(.2),'22_调高条04':lambda:shims(.4)}
def generate():
    parts={};stats=[]
    for name,fn in PARTS.items():
        s=fn()
        assert len(list(iterate(s,TopAbs_SOLID)))==1 and BRepCheck_Analyzer(s).IsValid(),name
        t=mesh(s)
        assert t.is_volume and t.is_watertight and t.body_count==1,name
        dims=t.extents.round(3).tolist()
        parts[name[:2]]=s
        if name[:2] in ['03','13','14']:t.apply_transform(trimesh.transformations.rotation_matrix(pi,[1,0,0]))
        t.apply_translation([0,0,-t.bounds[0,2]])
        path=OUT/'STL'/(name+'.stl')
        t.export(path)
        m=trimesh.load_mesh(path)
        assert m.is_volume and m.body_count==1 and m.is_watertight and abs(m.bounds[0,2])<1e-6
        stats.append(dict(part=name,mm=dims,mm3=round(volume(s),2),triangles=len(m.faces),closed=bool(m.is_volume)))
        print(name,dims,'closed',m.is_volume,flush=True)
    for item,ids,tests in [('TX_R',['11','12','13'],xiao(23)+switch_witness()),
                           ('TX_B',['11','12','14'],xiao(23)+switch_witness()),
                           ('RX',['02','03'],xiao(12.75))]:
        ss={i:parts[i] for i in ids}
        check_fit(item,ss,tests)
        step(item,list(ss.values()))
    step('GAUGE',[parts['01']])
    folder = OUT/'STL'/'备用面板'
    folder.mkdir(exist_ok=True)
    for diameter in [14.0,14.2]:
        for colour,blue in [('红队',False),('蓝队',True)]:
            t=mesh(rotate(lid(blue,diameter)))
            t.apply_translation([0,0,-t.bounds[0,2]])
            assert t.is_watertight and t.is_volume and t.body_count==1
            t.export(folder/f'{colour}_{diameter:.1f}mm.stl')
    (OUT/'设计源文件'/'checks.json').write_text(json.dumps(stats,ensure_ascii=False,indent=2))
if __name__=='__main__':generate()
