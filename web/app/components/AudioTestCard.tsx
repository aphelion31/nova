import { useEffect, useRef, useState } from "react";
import { Mic, RotateCcw, Square, Volume2 } from "lucide-react";

type TestPhase = "idle" | "recording" | "playing" | "error";

export function AudioTestCard({ audioDeviceId }: { audioDeviceId?: string }) {
  const [phase, setPhase] = useState<TestPhase>("idle");
  const [secsLeft, setSecsLeft] = useState(5);
  const [level, setLevel] = useState(0);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [clipUrl, setClipUrl] = useState<string | null>(null);

  const audioRef = useRef<HTMLAudioElement | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const recRef = useRef<MediaRecorder | null>(null);
  const ctxRef = useRef<AudioContext | null>(null);
  const timerRef = useRef<number | null>(null);
  const meterRef = useRef<number | null>(null);
  const urlRef = useRef<string | null>(null);

  const stopCapture = () => {
    if (timerRef.current !== null) {
      clearInterval(timerRef.current);
      timerRef.current = null;
    }
    if (meterRef.current !== null) {
      clearInterval(meterRef.current);
      meterRef.current = null;
    }
    if (recRef.current && recRef.current.state !== "inactive") {
      try {
        recRef.current.stop();
      } catch {
        // ignore stop race
      }
    }
    recRef.current = null;
    streamRef.current?.getTracks().forEach((t) => t.stop());
    streamRef.current = null;
    ctxRef.current?.close().catch(() => undefined);
    ctxRef.current = null;
    setLevel(0);
  };

  useEffect(() => {
    return () => {
      stopCapture();
      if (urlRef.current) URL.revokeObjectURL(urlRef.current);
    };
  }, []);

  const startTest = async () => {
    stopCapture();
    setErrorMsg(null);
    if (urlRef.current) {
      URL.revokeObjectURL(urlRef.current);
      urlRef.current = null;
      setClipUrl(null);
    }
    if (!navigator.mediaDevices?.getUserMedia || typeof MediaRecorder === "undefined") {
      setErrorMsg("Browser does not support microphone recording playback.");
      setPhase("error");
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({
        audio: audioDeviceId ? { deviceId: { exact: audioDeviceId } } : true,
        video: false,
      });
      streamRef.current = stream;

      try {
        const ctx = new AudioContext();
        ctxRef.current = ctx;
        const src = ctx.createMediaStreamSource(stream);
        const analyser = ctx.createAnalyser();
        analyser.fftSize = 256;
        src.connect(analyser);
        const bins = new Uint8Array(analyser.frequencyBinCount);
        meterRef.current = window.setInterval(() => {
          analyser.getByteFrequencyData(bins);
          let sum = 0;
          for (let i = 0; i < bins.length; i++) sum += bins[i];
          setLevel(Math.min(100, Math.round((sum / (bins.length * 128)) * 100)));
        }, 120);
      } catch {
        // AudioContext meter optional in restricted contexts
      }

      const chunks: BlobPart[] = [];
      const mr = new MediaRecorder(stream);
      recRef.current = mr;
      mr.ondataavailable = (ev) => {
        if (ev.data.size > 0) chunks.push(ev.data);
      };
      mr.onstop = () => {
        stream.getTracks().forEach((t) => t.stop());
        const blob = new Blob(chunks, { type: mr.mimeType || "audio/webm" });
        if (blob.size === 0) {
          setPhase("idle");
          return;
        }
        const nextUrl = URL.createObjectURL(blob);
        urlRef.current = nextUrl;
        setClipUrl(nextUrl);
        setPhase("playing");
        window.setTimeout(() => {
          const el = audioRef.current;
          if (el) {
            el.currentTime = 0;
            el.play().catch(() => undefined);
          }
        }, 40);
      };

      setPhase("recording");
      setSecsLeft(5);
      mr.start(250);

      let remaining = 5;
      timerRef.current = window.setInterval(() => {
        remaining -= 1;
        setSecsLeft(Math.max(0, remaining));
        if (remaining <= 0) {
          stopCapture();
        }
      }, 1000);
    } catch {
      stopCapture();
      setErrorMsg("Microphone unavailable for audio test.");
      setPhase("error");
    }
  };

  const replayClip = () => {
    const el = audioRef.current;
    if (!el || !clipUrl) return;
    el.currentTime = 0;
    setPhase("playing");
    el.play().catch(() => undefined);
  };

  return (
    <div className="space-y-2.5 rounded-[6px] border border-[#3D3D3D] bg-[#292929] p-3 text-xs text-white">
      <div className="flex items-center justify-between gap-2">
        <span className="flex items-center gap-1.5 font-semibold">
          <Volume2 className="h-4 w-4 text-[#4687ED]" />
          Test microphone &amp; speakers
        </span>
        {phase === "recording" ? (
          <button
            type="button"
            onClick={() => stopCapture()}
            className="inline-flex items-center gap-1 rounded-[4px] bg-[#CB2233] px-2.5 py-1 text-[11px] font-semibold text-white hover:bg-[#E04757]"
          >
            <Square className="h-3 w-3" /> Stop ({secsLeft}s)
          </button>
        ) : (
          <button
            type="button"
            onClick={() => startTest().catch(() => undefined)}
            className="inline-flex items-center gap-1 rounded-[4px] bg-[#246FE5] px-2.5 py-1 text-[11px] font-semibold text-white hover:bg-[#4687ED]"
          >
            <Mic className="h-3 w-3" /> {clipUrl ? "Test again" : "Record 5s test"}
          </button>
        )}
      </div>

      <p className="text-[11px] text-[#A3A3A3]">
        Records 5 seconds from your mic first, then plays it back on your speakers so open speakers do not feed back.
      </p>

      {phase === "recording" ? (
        <div className="h-2 w-full overflow-hidden rounded-full bg-[#141414]">
          <div className="h-full bg-[#1EC26A] transition-all" style={{ width: `${Math.max(8, level)}%` }} />
        </div>
      ) : null}

      {clipUrl ? (
        <div className="flex items-center justify-between gap-2 rounded bg-[#141414] px-2.5 py-1.5">
          <audio ref={audioRef} src={clipUrl} controls onEnded={() => setPhase("idle")} className="h-7 flex-1" />
          <button
            type="button"
            onClick={replayClip}
            className="inline-flex items-center gap-1 rounded bg-[#292929] px-2 py-1 text-[11px] text-[#C2C2C2] hover:bg-[#3D3D3D] hover:text-white"
          >
            <RotateCcw className="h-3 w-3" /> Replay
          </button>
        </div>
      ) : null}

      {errorMsg ? <p className="text-[11px] text-[#F24D5F]">{errorMsg}</p> : null}
    </div>
  );
}
