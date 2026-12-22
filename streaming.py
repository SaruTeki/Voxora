"""Bounded utterances with early previews and silence-based finalization."""
from collections import deque
from dataclasses import dataclass
import numpy as np

@dataclass
class SpeechChunk:
    audio: np.ndarray
    utterance: int
    final: bool
    started_at: float
    captured_at: float

class SpeechBuffer:
    def __init__(self,rate,interval=1.2,threshold=0.004,pause=0.3,max_seconds=8):
        self.rate=rate;self.interval=interval;self.threshold=threshold
        self.pause=pause;self.maximum=max(max_seconds,interval+1)
        self.preroll=deque(maxlen=max(1,int(rate*0.16/1024)))
        self.frames=[];self.count=0;self.silent=0;self.voiced_seconds=0;self.last_emit=0;self.utterance=0;self.started_at=0

    def feed(self,data,now):
        duration=len(data)/self.rate
        voiced=float(np.sqrt(np.mean(data**2)))>=self.threshold
        if not self.frames:
            if not voiced:self.preroll.append(data);return []
            self.utterance+=1;self.frames=list(self.preroll);self.preroll.clear()
            self.count=sum(len(f) for f in self.frames);self.started_at=now-duration-self.count/self.rate
        self.frames.append(data);self.count+=len(data)
        if voiced:self.voiced_seconds+=duration
        self.silent=0 if voiced else self.silent+duration
        seconds=self.count/self.rate
        final=self.silent>=self.pause or seconds>=self.maximum
        due=seconds-self.last_emit>=self.interval
        if not final and not due:return []
        if self.voiced_seconds<0.22:
            if final:self.reset()
            return []
        chunk=SpeechChunk(np.concatenate(self.frames),self.utterance,final,self.started_at,now)
        self.last_emit=seconds
        if final:self.reset()
        return [chunk]

    def reset(self):
        self.frames=[];self.count=0;self.silent=0;self.voiced_seconds=0;self.last_emit=0

    def flush(self):
        """Drop pending audio, for example while the local voice is speaking."""
        if self.frames:self.utterance+=1
        self.reset();self.preroll.clear()

def enqueue_latest(pending,chunk):
    """Replace a superseded preview without accumulating playback delay."""
    import queue
    while True:
        try:pending.put_nowait(chunk);return
        except queue.Full:
            try:pending.get_nowait()
            except queue.Empty:pass
