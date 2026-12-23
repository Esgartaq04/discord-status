import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pickCover } from './covers.mjs';

const hit = (trackName, artistName, n) => ({ trackName, artistName, artworkUrl100: `https://img/${n}/100x100bb.jpg` });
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

test('pickCover falls back to the generic picture', () => {
  assert.match(pickCover(results, 'Halo', 'Adele'), /1f3b5/);
  assert.match(pickCover([], 'Halo'), /1f3b5/);
});
