STYLE_KEYS=('font_family','font','bold','color','background','opacity','align','borderless','display_duration','original','original_size','original_color','lines','padding','show_header','show_status','show_tags','show_latency','click_through')
BOOL_KEYS=('bold','borderless','original','show_header','show_status','show_tags','show_latency','click_through')

def migrate_styles(config):
    for key in STYLE_KEYS:
        config.setdefault('mic_'+key,False if key=='original' else config[key])
    return config

def channel_key(channel,key):
    return ('mic_' if channel=='microphone' else '')+key

def validate_styles(config):
    import re
    for prefix in ('','mic_'):
        for key in ('color','background','original_color'):
            if not re.fullmatch(r'#[0-9a-fA-F]{6}',str(config[prefix+key])):raise ValueError('Couleur HEX invalide.')
        for key,lo,hi in [('font',12,60),('original_size',10,36),('opacity',.2,1),('display_duration',0,60),('lines',1,8),('padding',6,36)]:
            value=float(config[prefix+key])
            if not lo<=value<=hi:raise ValueError('Réglages de sous-titres hors limites.')
            config[prefix+key]=value if key=='opacity' else int(value)
        for key in BOOL_KEYS:config[prefix+key]=bool(config[prefix+key])
        if config[prefix+'align'] not in ('center','left','right'):raise ValueError('Réglages de sous-titres hors limites.')
    return config
