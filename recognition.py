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

def reliable_text(segments,preview=False):
    accepted=[]
    min_logprob=-1.8 if preview else -1.2
    silence_limit=.75 if preview else .6
    silent_logprob=-.9 if preview else -.7
    ratio_limit=3.2 if preview else 2.8
    for segment in segments:
        logprob=getattr(segment,'avg_logprob',0)
        silence=getattr(segment,'no_speech_prob',0)
        ratio=getattr(segment,'compression_ratio',0)
        if logprob<min_logprob or (silence>silence_limit and logprob<silent_logprob) or ratio>ratio_limit:continue
        accepted.append(segment.text.strip())
    return clean_text(' '.join(accepted))
