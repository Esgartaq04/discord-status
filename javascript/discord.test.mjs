import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import net from 'node:net';
import { test } from 'node:test';
import { findGame, showActivity, song, splitSong } from './discord.mjs';

const games = [
  { id: '1', name: 'Minecraft Dungeons', aliases: [] },
  { id: '2', name: 'Minecraft', aliases: ['MC'] },
];

test('findGame prefers the exact name, accepts aliases, suggests partial matches', () => {
  assert.equal(findGame(games, 'minecraft').game.id, '2');
  assert.equal(findGame(games, 'mc').game.id, '2');
  const miss = findGame(games, 'mine');
  assert.equal(miss.game, undefined);
  assert.deepEqual(miss.suggestions, ['Minecraft Dungeons', 'Minecraft']);
});

test('splitSong separates the artist at the last dash', () => {
  assert.deepEqual(splitSong('blinding lights - the weeknd'), { title: 'blinding lights', artist: 'the weeknd' });
  assert.deepEqual(splitSong('Song - Remix - Artist'), { title: 'Song - Remix', artist: 'Artist' });
  assert.deepEqual(splitSong('Anti-Hero'), { title: 'Anti-Hero' });
});

test('cli shows help by default and explains bad commands', () => {
  const cli = (...args) => spawnSync(process.execPath, ['cli.mjs', ...args], { cwd: import.meta.dirname, encoding: 'utf8' });
  for (const args of [[], ['help'], ['--help']]) assert.match(cli(...args).stdout, /Commands:/);
  for (const [args, message] of [[['minecraft'], /play minecraft/], [['play'], /Which game/], [['listen'], /Which song/], [['mine'], /Which coin/], [['code'], /Which file/]]) {
    const { status, stderr } = cli(...args);
    assert.equal(status, 1);
    assert.match(stderr, message);
  }
});

const frame = (op, payload) => {
  const body = Buffer.from(JSON.stringify(payload));
  const header = Buffer.alloc(8);
  header.writeUInt32LE(op, 0);
  header.writeUInt32LE(body.length, 4);
  return Buffer.concat([header, body]);
};

// Fake Discord: records what the client sends and lets the test reply to each message.
async function fakeDiscord(t, reply) {
  const prefix = `\\\\.\\pipe\\discord-status-test-${process.pid}-${Math.random()}-`;
  const received = [];
  const server = net.createServer((socket) => {
    socket.on('error', () => {});
    socket.on('data', (d) => {
      while (d.length) {
        const end = 8 + d.readUInt32LE(4);
        const msg = { op: d.readUInt32LE(0), ...JSON.parse(d.subarray(8, end)) };
        d = d.subarray(end);
        received.push(msg);
        reply(socket, msg);
      }
    });
  });
  await new Promise((resolve) => server.listen(prefix + 3, resolve));
  t.after(() => server.close());
  return { prefix, received };
}

test('showActivity handshakes, answers pings, sets the activity, reports disconnect', async (t) => {
  const { prefix, received } = await fakeDiscord(t, (socket, msg) => {
    if (msg.op === 0) {
      // READY split across two writes, with a ping glued to its end
      const bytes = Buffer.concat([frame(1, { cmd: 'DISPATCH', evt: 'READY' }), frame(3, { n: 7 })]);
      socket.write(bytes.subarray(0, 5));
      setTimeout(() => socket.write(bytes.subarray(5)), 20);
    } else if (msg.cmd === 'SET_ACTIVITY') socket.write(frame(1, { cmd: 'SET_ACTIVITY', data: {} }));
    else if (msg.op === 4) setTimeout(() => socket.end(), 20);
  });
  let shown = 0;
  await assert.rejects(showActivity('42', song({ title: 'Song', artist: 'Artist', cover: 'https://img/1.jpg', length: 60 }), () => shown++, prefix), /closed the connection/);
  assert.equal(shown, 1);
  assert.deepEqual(received[0], { op: 0, v: 1, client_id: '42' });
  assert.equal(received[1].args.pid, process.pid);
  const { timestamps, ...activity } = received[1].args.activity;
  assert.deepEqual(activity, { type: 2, name: 'Apple Music', details: 'Song', state: 'Artist', assets: { large_image: 'https://img/1.jpg' } });
  assert.equal(timestamps.end - timestamps.start, 60);
  assert.deepEqual(received[2], { op: 4, n: 7 });
});

test('showActivity surfaces a refusal and a missing Discord', async (t) => {
  const { prefix } = await fakeDiscord(t, (socket) => socket.write(frame(2, { code: 4000, message: 'Invalid Client ID' })));
  await assert.rejects(showActivity('bad', { type: 0 }, () => {}, prefix), /Invalid Client ID/);
  await assert.rejects(showActivity('42', { type: 0 }, () => {}, prefix + 'nope-'), /Is the desktop app running/);
});

test('showActivity starts a song again when it ends, but reports it once', async (t) => {
  let sets = 0;
  const { prefix } = await fakeDiscord(t, (socket, msg) => {
    if (msg.op === 0) socket.write(frame(1, { cmd: 'DISPATCH', evt: 'READY' }));
    else if (++sets === 3) socket.end();
    else socket.write(frame(1, { cmd: 'SET_ACTIVITY', data: {} }));
  });
  let shown = 0;
  await assert.rejects(showActivity('42', { type: 2, length: 250 }, () => shown++, prefix), /closed the connection/);
  assert.equal(sets, 3);
  assert.equal(shown, 1);
});
