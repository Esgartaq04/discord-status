import assert from 'node:assert/strict';
import { PassThrough } from 'node:stream';
import { test } from 'node:test';
import { gameSearch, pickGame } from './picker.mjs';

const games = [
  { id: '1', name: 'Minecraft Dungeons' },
  { id: '2', name: 'Minecraft', aliases: ['MC'] },
  { id: '3', name: 'Pokémon Legends: Arceus', aliases: [] },
  { id: '4', name: "Baldur's Gate III", aliases: [] },
  { id: '5', name: 'Forza', aliases: [] },
];
const names = (query) => gameSearch(games)(query).map((g) => g.name);

test('gameSearch ranks matches and forgives typos, accents and punctuation', () => {
  assert.deepEqual(names('mine'), ['Minecraft', 'Minecraft Dungeons']);
  assert.equal(names('minecarft')[0], 'Minecraft');
  assert.equal(names('mc')[0], 'Minecraft');
  assert.equal(names('pokemon arceus')[0], 'Pokémon Legends: Arceus');
  assert.equal(names('baldurs gate')[0], "Baldur's Gate III");
  assert.deepEqual(names('qqqq'), []);
  assert.deepEqual(names("'"), []);
});

async function press(...keys) {
  const input = Object.assign(new PassThrough(), { raw: [], setRawMode(on) { this.raw.push(on); } });
  const picked = pickGame(games, [games[4]], input, new PassThrough());
  for (const key of keys) input.write(key);
  const game = await picked;
  assert.deepEqual(input.raw, [true, false], 'the terminal is restored');
  return game?.name;
}

test('pickGame types, moves, deletes, chooses and cancels', async () => {
  const [down, up, backspace, enter, ctrlC] = ['\x1b[B', '\x1b[A', '\x7f', '\r', '\x03'];
  assert.equal(await press(enter), 'Forza'); // popular list before typing
  assert.equal(await press('mine', enter), 'Minecraft');
  assert.equal(await press('mine', down, enter), 'Minecraft Dungeons');
  assert.equal(await press('mine', down, down, down, up, enter), 'Minecraft');
  assert.equal(await press('minq', backspace, enter), 'Minecraft');
  assert.equal(await press('qqqq', enter, ctrlC), undefined); // Enter with no matches does nothing
});
