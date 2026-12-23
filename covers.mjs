const GENERIC_COVER = 'https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/72x72/1f3b5.png';

// Ignore case and accents, so "beyonce" matches "Beyoncé".
export const fold = (s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

// The top search hit is often a cover version or an unrelated song, so require title and artist to match.
export function pickCover(results, title, artist = '') {
  const t = fold(title);
  const matches = results.filter(
    (r) => r.artworkUrl100 && fold(r.trackName).includes(t) && fold(r.artistName).includes(fold(artist)),
  );
  const best = matches.find((r) => fold(r.trackName) === t) ?? matches[0];
  return best?.artworkUrl100.replace('100x100', '512x512') ?? GENERIC_COVER;
}

export async function findCover(title, artist) {
  try {
    const query = new URLSearchParams({ term: `${title} ${artist ?? ''}`.trim(), entity: 'song', limit: '50' });
    const res = await fetch(`https://itunes.apple.com/search?${query}`, { signal: AbortSignal.timeout(5000) });
    return pickCover((await res.json()).results, title, artist);
  } catch {
    return GENERIC_COVER; // a missing picture should not stop the status
  }
}
