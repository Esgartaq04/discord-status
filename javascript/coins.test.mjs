import assert from 'node:assert/strict';
import { test } from 'node:test';
import { coinApplication, mining, toCoins } from './coins.mjs';
import { findGame } from './discord.mjs';

test('coins are found by name or ticker and shown with their logo', () => {
  const coins = toCoins([
    { name: 'Bitcoin Cash', symbol: 'bch', image: 'https://img/bch.png' },
    { name: 'Bitcoin', symbol: 'btc', image: 'https://img/btc.png' },
  ]);
  assert.equal(findGame(coins, 'bitcoin').game.ticker, 'BTC');
  assert.deepEqual(mining(findGame(coins, 'BTC').game), {
    type: 3,
    name: 'Bitcoin being Mined',
    details: 'Bitcoin (BTC)',
    assets: { large_image: 'https://img/btc.png' },
  });
});

test('each coin gets its own application, never one of a detectable game', () => {
  const games = [
    { id: '1', icon_hash: 'x', executables: [] },
    { id: '2', icon_hash: null, executables: [{ name: 'game.exe' }] },
    { id: '3', icon_hash: null, executables: [] },
    { id: '4' },
  ];
  assert.deepEqual([0, 1, 2].map((place) => coinApplication(games, place)), ['3', '4', undefined]);
});
