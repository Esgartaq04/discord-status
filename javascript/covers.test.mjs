import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pickDetails, toSongs } from './covers.mjs';

const hit = (trackName, artistName, n) => ({
  trackName,
  artistName,
  artworkUrl100: `https://img/${n}/100x100bb.jpg`,
  trackTimeMillis: n * 1000,
});
const pickCover = (...args) => pickDetails(...args).cover;
const results = [
  hit('Halo', 'Rockabye Baby!', 1),
  hit('Halo (Live)', 'Beyoncé', 2),
  hit('Halo', 'Beyoncé', 3),
];

test('pickCover matches title and artist, prefers the exact title, ignores accents', () => {
  assert.equal(pickCover(results, 'halo', 'beyonce'), 'https://img/3/512x512bb.jpg');
  assert.equal(pickCover(results, 'Halo (Live)', 'Beyoncé'), 'https://img/2/512x512bb.jpg');
  assert.equal(pickCover(results, 'Halo'), 'https://img/1/512x512bb.jpg');
});

test('pickDetails corrects what was typed when the song is found, and keeps it otherwise', () => {
  const found = pickDetails(results, 'halo', 'beyonce');
  assert.deepEqual([found.title, found.artist, found.length], ['Halo', 'Beyoncé', 3000]);
  const missing = pickDetails([], 'my song', 'me');
  assert.deepEqual([missing.title, missing.artist, missing.length], ['my song', 'me', undefined]);
});

test('pickCover falls back to the generic picture', () => {
  assert.match(pickCover(results, 'Halo', 'Adele'), /1f3b5/);
  assert.match(pickCover([], 'Halo'), /1f3b5/);
});

test('toSongs lists each song once, with its own cover', () => {
  const songs = toSongs([...results, hit('Halo', 'Beyoncé', 9)], 8);
  assert.deepEqual(songs.map((s) => s.name), ['Halo - Rockabye Baby!', 'Halo (Live) - Beyoncé', 'Halo - Beyoncé']);
  assert.deepEqual(songs[2], { name: 'Halo - Beyoncé', title: 'Halo', artist: 'Beyoncé', cover: 'https://img/3/512x512bb.jpg', length: 3000 });
});
