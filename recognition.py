"""Conservative filtering: do not deduplicate separate spoken utterances."""
import re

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

def accept_segment(segment,preview=False):
    logprob=float(getattr(segment,'avg_logprob',0) or 0)
    silence=float(getattr(segment,'no_speech_prob',0) or 0)
    ratio=float(getattr(segment,'compression_ratio',0) or 0)
    min_logprob=-1.8 if preview else -1.5
    silence_limit=.75 if preview else .68
    silent_logprob=-.9 if preview else -.8
    ratio_limit=3.2 if preview else 3.0
    if logprob<min_logprob or (silence>silence_limit and logprob<silent_logprob) or ratio>ratio_limit:return False
    return bool(str(getattr(segment,'text','')).strip())

def reliable_text(segments,preview=False):
    return clean_text(' '.join(segment.text.strip() for segment in segments if accept_segment(segment,preview)))
