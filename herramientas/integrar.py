#!/usr/bin/env python3
"""Añade a un escritorio guardado las integraciones que le falten: juegos, lanzadores y fondos.
Uso: integrar.py <perfil>   (no puede ser el que está en uso)"""
import os, sys
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from editar_paneles import *
R=os.path.expanduser('~/.local/share/escritorios/'); n=sys.argv[1]
if open(R+'actual').read().strip()==n: sys.exit(f'«{n}» está en uso: cambia antes a otro escritorio.')
f=f'{R}{n}/archivos/plasma-org.kde.plasma.desktop-appletsrc'; s=parse(open(f).read()); todos=list(applets(s)); k=0
for c,menu,p in todos:
    if not (p.endswith('.menu') or p in ('org.kde.plasma.kickoff','org.kde.plasma.kicker','org.kde.plasma.kickerdash')): continue
    hay={q.split('.')[-1] for d,_,q in todos if d==c}; antes=menu
    for w in ('waywallen','juegos','launchers'):
        if w not in hay: antes=add(s,c,'esc.'+w,antes); k+=1
if k:
    open(f+'.nuevo','w').write(dump(s)); os.replace(f+'.nuevo',f)
print(f'{n}: {k} widgets añadidos')
