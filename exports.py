import json
from pathlib import Path
from datetime import datetime

def channel_records(history,channel):
    return [dict(row) for row in history if row.get('channel','discord')==channel]

def write_channel(history,channel,path):
    records=channel_records(history,channel);path=Path(path)
    if path.suffix.lower()=='.txt':
        path.write_text('\n\n'.join(f"[{r.get('time','')}] {r.get('original','')}\n→ {r.get('translation','')}" for r in records),'utf-8')
    else:path.write_text(json.dumps(records,ensure_ascii=False,indent=2),'utf-8')
    return path

def write_merged(history,path):
    records=[dict(row) for row in history]
    records.sort(key=lambda row:(row.get('time',''),row.get('channel','')))
    path=Path(path)
    if path.suffix.lower()=='.txt':
        path.write_text('\n\n'.join(f"[{r.get('time','')}] {'Discord' if r.get('channel','discord')=='discord' else 'Micro'}\n{r.get('original','')}\n→ {r.get('translation','')}" for r in records),'utf-8')
    else:path.write_text(json.dumps(records,ensure_ascii=False,indent=2),'utf-8')
    return path

def write_separate(history,directory):
    stamp=datetime.now().strftime('%Y%m%d-%H%M%S-%f')
    return [write_channel(history,channel,Path(directory)/f'Voxora-{name}-{stamp}.json') for channel,name in [('discord','Discord'),('microphone','Microphone')]]
