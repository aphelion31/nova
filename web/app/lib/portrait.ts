import { createAvatarDataUri } from "inkfolk";

const cache = new Map<string, string>();

/** Inkfolk portrait for a person as a data URI, or "" when there is no name to seed it. */
export function portrait(name: string): string {
  const seed = name.trim().toLowerCase().slice(0, 128);
  if (!seed) return "";
  let uri = cache.get(seed);
  if (!uri) {
    uri = createAvatarDataUri({ style: "folk", seed, size: 96, motion: false });
    // ponytail: the prejoin preview seeds on every keystroke, so reset instead of growing forever
    if (cache.size > 500) cache.clear();
    cache.set(seed, uri);
  }
  return uri;
}
