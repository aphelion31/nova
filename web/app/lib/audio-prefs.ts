export interface AudioPrefs {
  noiseSuppression: boolean;
  echoCancellation: boolean;
}

const AUDIO_PREFS_KEY = "nova.audioSettings";

export function loadAudioPrefs(): AudioPrefs {
  try {
    const raw = localStorage.getItem(AUDIO_PREFS_KEY);
    if (!raw) return { noiseSuppression: true, echoCancellation: true };
    const parsed = JSON.parse(raw) as Partial<AudioPrefs>;
    return {
      noiseSuppression: parsed.noiseSuppression ?? true,
      echoCancellation: parsed.echoCancellation ?? true,
    };
  } catch {
    return { noiseSuppression: true, echoCancellation: true };
  }
}

export function saveAudioPrefs(prefs: AudioPrefs) {
  try {
    localStorage.setItem(AUDIO_PREFS_KEY, JSON.stringify(prefs));
  } catch {
    // ignore storage errors
  }
}

export function safeDecodeUri(uri: string): string {
  const cleaned = uri.replace(/^https?:\/\//i, "");
  try {
    return decodeURI(cleaned);
  } catch {
    return cleaned;
  }
}

export function isSafeHttpUrl(raw: string): boolean {
  try {
    const u = new URL(raw.trim());
    return (u.protocol === "http:" || u.protocol === "https:") && !u.username && !u.password;
  } catch {
    return false;
  }
}

export function extractYoutubeId(rawUrl: string): string | null {
  try {
    const u = new URL(rawUrl);
    let candidate = "";
    if (u.hostname.includes("youtu.be")) {
      candidate = u.pathname.replace(/^\//, "").split("/")[0] || "";
    } else if (u.hostname.includes("youtube.com") || u.hostname.includes("youtube-nocookie.com")) {
      candidate =
        u.searchParams.get("v") ||
        (u.pathname.startsWith("/shorts/") ? u.pathname.split("/")[2] : "") ||
        (u.pathname.startsWith("/embed/") ? u.pathname.split("/")[2] : "") ||
        (u.pathname.startsWith("/live/") ? u.pathname.split("/")[2] : "") ||
        "";
    }
    return /^[a-zA-Z0-9_-]{11}$/.test(candidate) ? candidate : null;
  } catch {
    return null;
  }
}
