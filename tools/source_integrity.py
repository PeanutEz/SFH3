"""Record or verify SHA256 for every file under the read-only source export."""
from asset_layout import asset_path
import argparse
import concurrent.futures
import hashlib
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/'SFH3_datas'
MANIFEST=asset_path('source-integrity.json')

def hash_file(path):
    with path.open('rb') as handle:
        digest=hashlib.file_digest(handle,'sha256').hexdigest()
    return {'path':path.relative_to(SOURCE).as_posix(),'size':path.stat().st_size,'sha256':digest}

def snapshot():
    paths=[p for p in sorted(SOURCE.rglob('*')) if p.is_file()]
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        files=list(pool.map(hash_file,paths))
    return {'schema_version':1,'source_root':'SFH3_datas','algorithm':'sha256','file_count':len(files),'byte_count':sum(f['size'] for f in files),'files':files}

def main():
    parser=argparse.ArgumentParser();parser.add_argument('--record',action='store_true');args=parser.parse_args()
    current=snapshot()
    if args.record:
        MANIFEST.write_text(json.dumps(current,indent=2),encoding='utf8');print('Recorded',current['file_count'],'source files',current['byte_count'],'bytes')
    else:
        stored=json.loads(MANIFEST.read_text());assert current==stored,'Source export differs from recorded file hashes'
        print('Verified',current['file_count'],'source files',current['byte_count'],'bytes')

if __name__=='__main__':main()
