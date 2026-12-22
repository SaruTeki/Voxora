"""Conservative filtering: do not deduplicate separate spoken utterances."""
import re
import unicodedata

# Whisper often invents subtitle credits on silence, noise or music.
HALLUCINATION_PHRASES=(
    'amara.org','amara org',
    'sous titres realises par la communaute','sous titre realises par la communaute','sous titres par la communaute',
    'subtitles directed by the community','subtitles created by the community','subtitles by the community','subtitles by amara',
    'subtitulos realizados por la comunidad','subtitulos por la comunidad',
    'untertitel von der community','untertitel erstellt von der community',
    'sottotitoli realizzati dalla community','legendas pela comunidade','legendas realizadas pela comunidade',
)

def _plain(text):
    value=unicodedata.normalize('NFKD',str(text).casefold())
    value=''.join(ch for ch in value if not unicodedata.combining(ch))
    return re.sub(r'[^a-z0-9.]+',' ',value).strip()

def is_hallucination(text):
    value=_plain(text)
    if not value:return False
    if any(phrase in value for phrase in HALLUCINATION_PHRASES):return True
    return 'amara' in value and any(word in value for word in ('communaute','community','comunidad','comunidade'))

def clean_text(text):
    words=str(text).strip().split()
    # Remove decoder loops, while preserving ordinary intentional repetition.
    for width in range(1,13):
        result=[];i=0
        while i<len(words):
            phrase=words[i:i+width]
            key=lambda seq:[re.sub(r'[^\w]','',w.casefold()) for w in seq]
            repeats=1
            while len(phrase)==width and key(words[i+repeats*width:i+(repeats+1)*width])==key(phrase):repeats+=1
            minimum=5 if width==1 else 3
            if repeats>=minimum:result.extend(phrase);i+=width*repeats
            else:result.append(words[i]);i+=1
        words=result
    return ' '.join(words)

def reliable_text(segments):
    accepted=[]
    for segment in segments:
        logprob=getattr(segment,'avg_logprob',0)
        silence=getattr(segment,'no_speech_prob',0)
        ratio=getattr(segment,'compression_ratio',0)
        if logprob < -1.2 or (silence>.6 and logprob<-.7) or ratio>2.8:continue
        text=segment.text.strip()
        if not text or is_hallucination(text) or not any(ch.isalnum() for ch in text):continue
        accepted.append(text)
    return clean_text(' '.join(accepted))
