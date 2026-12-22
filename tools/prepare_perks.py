"""Original names, descriptions, values and icon frames for every source perk."""
from asset_layout import asset_path, asset_ref
import re
import prepare_assets as p
from prepare_missions import LiteralReader
from prepare_ui import UIScene

def icon_sources():
    sources={}
    for sid in (2327,2034):
        for label in p.frames(sid)[1]:
            if label['name'] not in sources:sources[label['name']]=(sid,label['frame'])
    return sources

def export_icon(label,filename,sources):
    """Render one perk-clip frame label, cropped to its painted bounds."""
    sid,frame=sources[label]
    p.raster(p.svg_canvas(96,96,UIScene('perk').render(sid,frame),offset=(48,48)),asset_path(filename))
    im=p.Image.open(asset_path(filename)).convert('RGBA');box=im.getbbox()
    if not box:return {}
    im.crop(box).save(asset_path(filename))
    return {'icon':asset_ref(filename),'icon_width':box[2]-box[0],'icon_height':box[3]-box[1],'source_symbol':sid,'source_frame':frame}

def armor_icon(record,sources):
    """ItemBox.as InitPerk: armorPerk boxes with an armorname show perk frame "_"+sprite."""
    label='_'+record['sprite']
    if not record['armor_name'] or label not in sources:return {}
    art=export_icon(label,f"armor_icon_{record['id']}.png",sources)
    return {'armor_'+key:value for key,value in art.items()}

def main():
    source=(p.SOURCE/'scripts/Stats_Perks.as').read_text(encoding='utf8').split('public static function addItem(',1)[0]
    sources=icon_sources()
    records=[]
    for match in re.finditer(r'\baddItem\(',source):
        args=LiteralReader(source[match.end():]).sequence(')')
        typ,ident,name,armor,value,cost,clash,desc=args
        record={'id':ident,'name':name,'description':desc,'armor_name':armor,'type':typ,'value':value,'level_cost':cost,'clash':clash,'sprite':ident}
        if ident in sources:record.update(export_icon(ident,f'perk_{ident}.png',sources))
        record.update(armor_icon(record,sources))
        records.append(record)
    p.dump(asset_path('perks.json'),{'schema_version':1,'perks':records,'source':'Stats_Perks.Init; source symbol frame labels'})
    print('Perks',len(records),flush=True)

if __name__=='__main__':main()
