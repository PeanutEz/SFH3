"""Content-addressed cache for the complete original asset pipeline."""
from asset_layout import asset_path
import hashlib
import json
from pathlib import Path
import source_integrity

ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'assets/derived'
STAMP=asset_path('asset-cache.json')
EXCLUDE={'asset-cache.json','asset-validation.json','source-integrity.json'}

def digest(path):
    with path.open('rb') as stream:return hashlib.file_digest(stream,'sha256').hexdigest()

def input_digest():
    current=source_integrity.snapshot()
    reference=json.loads(source_integrity.MANIFEST.read_text())
    if current!=reference:raise RuntimeError('Read-only SFH3_datas differs from recorded source hashes')
    scripts={path.name:digest(path) for path in sorted((ROOT/'tools').glob('*.py'))}
    return hashlib.sha256(json.dumps({'source':reference,'scripts':scripts},sort_keys=True).encode()).hexdigest()

def record(inputs=None):
    files={p.relative_to(OUT).as_posix():{'size':p.stat().st_size,'sha256':digest(p)} for p in sorted(OUT.rglob('*')) if p.is_file() and p.name not in EXCLUDE}
    STAMP.write_text(json.dumps({'schema_version':2,'input_digest':inputs or input_digest(),'outputs':files},indent=2),encoding='utf8')
    return len(files)

def valid(inputs):
    if not STAMP.exists():return False
    data=json.loads(STAMP.read_text())
    if data.get('schema_version')!=2:return False
    if data['input_digest']!=inputs:return False
    current={p.relative_to(OUT).as_posix() for p in OUT.rglob('*') if p.is_file() and p.name not in EXCLUDE}
    if current!=set(data['outputs']):return False
    for name,meta in data['outputs'].items():
        path=OUT/name
        if not path.exists() or path.stat().st_size!=meta['size'] or digest(path)!=meta['sha256']:return False
    return True
