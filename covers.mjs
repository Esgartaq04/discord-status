import { setTimeout as sleep } from 'node:timers/promises';

const GENERIC_COVER = 'https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/72x72/1f3b5.png';

// Ignore case and accents, so "beyonce" matches "Beyoncé".
export const fold = (s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

// The top search hit is often a cover version or an unrelated song, so require title and artist to match.
export function pickDetails(results, title, artist = '') {
  const t = fold(title);
  const matches = results.filter(
    (r) => r.artworkUrl100 && fold(r.trackName).includes(t) && fold(r.artistName).includes(fold(artist)),
  );
  const best = matches.find((r) => fold(r.trackName) === t) ?? matches[0];
  if (!best) return { title, artist, cover: GENERIC_COVER };
  return {
    title: best.trackName,
    artist: best.artistName,
    cover: best.artworkUrl100.replace('100x100', '512x512'),
    length: best.trackTimeMillis,
  };
}

async function fetchSongs(term, signal) {
  const query = new URLSearchParams({ term, entity: 'song', limit: '50' });
  const res = await fetch(`https://itunes.apple.com/search?${query}`, { signal });
  if (!res.ok) throw new Error(`Apple's song search is not answering (HTTP ${res.status}). Wait a minute and try again.`);
  return (await res.json()).results;
}

export function toSongs(results, limit) {
  const byName = new Map(); // the same song is often listed once per album
  for (const r of results) {
    const name = `${r.trackName} - ${r.artistName}`;
    if (!byName.has(name)) {
      byName.set(name, { name, ...pickDetails([r], r.trackName) });
    }
  }
  return [...byName.values()].slice(0, limit);
}

// Waits for a pause in typing, because Apple allows only about 20 searches a minute.
export async function searchSongs(query, limit, signal) {
  await sleep(400, undefined, { signal });
  try {
    return toSongs(await fetchSongs(query, AbortSignal.any([signal, AbortSignal.timeout(5000)])), limit);
  } catch (err) {
    throw err instanceof TypeError || err.name === 'TimeoutError' ? new Error("Could not reach Apple's song search.") : err;
  }
}

export async function findDetails(title, artist) {
  try {
    return pickDetails(await fetchSongs(`${title} ${artist ?? ''}`.trim(), AbortSignal.timeout(5000)), title, artist);
  } catch {
    return { title, artist, cover: GENERIC_COVER }; // a missing picture should not stop the status
  }
}
