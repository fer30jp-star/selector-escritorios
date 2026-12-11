"""Edición de plasma-org.kde.plasma.desktop-appletsrc (paneles y widgets)."""
import re
def parse(t):
    s=[['',[]]]
    for l in t.splitlines():
        if l.startswith('['): s.append([l,[]])
        elif l.strip(): s[-1][1].append(l)
    return s
def dump(s): return '\n\n'.join('\n'.join(([h] if h else [])+b) for h,b in s if b or h)+'\n'
def sec(s,h):
    for x in s:
        if x[0]==h: return x[1]
    s.append([h,[]]); return s[-1][1]
def put(s,h,k,v):
    b=sec(s,h)
    for i,l in enumerate(b):
        if l.split('=')[0]==k: b[i]=f'{k}={v}'; return
    b.append(f'{k}={v}')
def get(s,h,k):
    for x in s:
        if x[0]==h:
            for l in x[1]:
                a,_,v=l.partition('=')
                if a==k: return v
def applets(s):
    """(contenedor, applet, plugin)"""
    for h,_ in list(s):
        m=re.fullmatch(r'\[Containments\]\[(\d+)\]\[Applets\]\[(\d+)\]',h)
        if m: yield (*m.groups(), get(s,h,'plugin'))
def max_id(s): return max(int(x) for h,_ in s for x in re.findall(r'\]?\[(?:Applets|Containments)\]\[(\d+)\]',h))
def drop(s,c,a):
    s[:]=[x for x in s if not x[0].startswith(f'[Containments][{c}][Applets][{a}]')]
    o=get(s,f'[Containments][{c}][General]','AppletOrder')
    if o: put(s,f'[Containments][{c}][General]','AppletOrder',';'.join(x for x in o.split(';') if x!=a))
def add(s,c,plugin,after=None):
    n=str(max_id(s)+1); s.append([f'[Containments][{c}][Applets][{n}]',['immutability=1',f'plugin={plugin}']])
    g=f'[Containments][{c}][General]'; o=(get(s,g,'AppletOrder') or '').split(';'); o=[x for x in o if x]
    o.insert(o.index(after)+1 if after in o else len(o),n); put(s,g,'AppletOrder',';'.join(o)); return n
