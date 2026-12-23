"""Extract explicit Rust files from a response, without repairing any source."""
import re,sys,json
from pathlib import Path

def extract(folder):
 text=(folder/'response.md').read_text();sources={}
 for b in re.finditer(r'^```([^\n]*)\n(.*?)^```',text,re.M|re.S):
  lang=b[1].strip().lower();source=b[2];before=text[max(0,b.start()-300):b.start()];name=None
  if lang in ('toml','cargo.toml') and '[package]' in source:name='Cargo.toml'
  elif lang in ('rust','rs'):
   explicit=re.match(r'\s*//\s*((?:src/)?[A-Za-z_][A-Za-z_0-9/]*\.rs)\s*\n',source)
   if explicit:name=explicit[1]
   else:
    heading=re.findall(r'(?:src/)?[A-Za-z_][A-Za-z_0-9/]*\.rs',before)
    if heading:name=heading[-1]
    elif 'fn main(' in source:name='src/main.rs'
   if name and not name.startswith('src/'):name='src/'+name
  if name:
   if '..' in name or name.startswith('/'):raise ValueError('Invalid path')
   if name in sources:raise ValueError('Ambiguous duplicate '+name)
   sources[name]=source
 if 'Cargo.toml' not in sources or 'src/main.rs' not in sources:raise ValueError('Missing complete manifest or entry point')
 for name,source in sources.items():
  path=folder/'project'/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(source)
 (folder/'extracted.json').write_text(json.dumps({name:len(s) for name,s in sources.items()},indent=2))
 return sources
if __name__=='__main__':
 print(json.dumps(list(extract(Path(sys.argv[1]))),indent=2))
