"""Copy unmodified original menu, six match tracks and scripted mission music."""
from asset_layout import asset_path, asset_ref
import hashlib
import json
import re
import shutil
import prepare_assets as p

def track(cls,name):
    source=(p.SOURCE/f'scripts/{cls}.as').read_text(encoding='utf8')
    relative=re.search(r'\[Embed\(source="/([^\"]+)"',source)[1]
    path=p.SOURCE/'scripts'/relative;target=asset_path(f'music_{cls[2:].lower()}.mp3');shutil.copyfile(path,target)
    return {'id':cls,'name':name,'path':asset_ref(target.name),'source':str(path.relative_to(p.SOURCE)).replace('\\','/'),'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}

def main():
    source=(p.SOURCE/'scripts/SH.as').read_text(encoding='utf8')
    classes=re.search(r'songList = \[([^]]+)\]',source)[1].split(',')
    names=json.loads('['+re.search(r'songNames = \[([^]]+)\]',source)[1]+']')
    p.dump(asset_path('music.json'),{'schema_version':1,'menu':track('M_Menu','Strike Force Heroes 3 menu'),'tracks':[track(cls,name) for cls,name in zip(classes,names)],'special':[track('M_SFH','Strike Force Heroes'),track('M_French','French'),track('M_Mute','Silence')],'source_song_list':classes,'volume':0.8,'loop':True,'source':'SH.Init songList/songNames; Stats_Missions scripted song overrides'})

if __name__=='__main__':main()
