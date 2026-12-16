"""Bounded utterances with early previews and silence-based finalization."""
from collections import deque
from dataclasses import dataclass
import queue
import threading
import time
import numpy as np

@dataclass
class SpeechChunk:
    audio: np.ndarray
    utterance: int
    final: bool
    started_at: float
    captured_at: float

class SpeechBuffer:
    FIRST_PREVIEW=0.8
    MIN_VOICED=0.15
    def __init__(self,rate,interval=1.2,threshold=0.004,pause=0.3,max_seconds=6):
        self.rate=rate;self.interval=interval;self.threshold=float(threshold)
        self.pause=pause;self.maximum=max(max_seconds,interval+1)
        self.preroll=deque(maxlen=max(1,int(rate*0.16/1024)))
        self.utterance=0;self.preroll_seconds=0.0;self.reset()

    @property
    def active(self):return bool(self.frames)

    def set_threshold(self,value):self.threshold=float(value)

    def feed(self,data,now):
        duration=len(data)/self.rate
        rms=float(np.sqrt(np.mean(np.square(data)))) if len(data) else 0.0
        voiced=rms>=self.threshold
        if not self.frames:
            if not voiced:self.preroll.append(data);return []
            self.utterance+=1;self.frames=list(self.preroll);self.preroll.clear()
            self.count=sum(len(f) for f in self.frames);self.preroll_seconds=self.count/self.rate
            self.started_at=now-duration-self.preroll_seconds
            self.silent=0.0;self.voiced_seconds=0.0
        self.frames.append(data);self.count+=len(data)
        if voiced:self.voiced_seconds+=duration;self.silent=0.0
        else:self.silent+=duration
        seconds=self.count/self.rate
        speech_seconds=max(0.0,seconds-self.preroll_seconds)
        final=self.silent>=self.pause or seconds>=self.maximum
        first_preview=self.last_emit==0 and speech_seconds>=self.FIRST_PREVIEW
        due=speech_seconds-self.last_emit>=self.interval or first_preview
        if not final and not due:return []
        if self.voiced_seconds<self.MIN_VOICED:
            if final:self.reset()
            return []
        chunk=SpeechChunk(np.concatenate(self.frames),self.utterance,final,self.started_at,now)
        self.last_emit=speech_seconds
        if final:self.reset()
        return [chunk]

    def reset(self):
        self.frames=[];self.count=0;self.silent=0;self.voiced_seconds=0;self.last_emit=0

class LatestChunks:
    """Keep the newest preview and never drop a final chunk for a preview."""
    def __init__(self):
        self.condition=threading.Condition();self.preview=None;self.finals=deque()
    def put(self,item):
        chunk=item[0]
        with self.condition:
            if chunk.final:
                self.finals.append(item)
                # A pending preview of the same utterance is now obsolete.
                if self.preview is not None and self.preview[0].utterance<=chunk.utterance:self.preview=None
            else:self.preview=item
            self.condition.notify()
    def get(self,timeout=None):
        with self.condition:
            deadline=None if timeout is None else time.monotonic()+timeout
            while self.preview is None and not self.finals:
                if deadline is None:self.condition.wait();continue
                remaining=deadline-time.monotonic()
                if remaining<=0:raise queue.Empty
                self.condition.wait(remaining)
            if self.finals:return self.finals.popleft()
            item=self.preview;self.preview=None;return item
    def has_newer(self,chunk):
        with self.condition:
            if self.finals and self.finals[-1][0].utterance>=chunk.utterance:return True
            return bool(self.preview is not None and self.preview[0].utterance>=chunk.utterance)
