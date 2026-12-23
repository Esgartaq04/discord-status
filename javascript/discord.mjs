import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import net from 'node:net';

export function findGame(games, query) {
  const q = query.toLowerCase();
  const game =
    games.find((g) => g.name.toLowerCase() === q) ??
    games.find((g) => g.aliases?.some((a) => a.toLowerCase() === q));
  const suggestions = [...new Set(games.map((g) => g.name))].filter((n) => n.toLowerCase().includes(q));
  return { game, suggestions };
}

// "song - artist", split at the last dash because titles can contain one ("Song - Remix - Artist").
export function splitSong(text) {
  const at = text.lastIndexOf(' - ');
  return at < 0 ? { title: text } : { title: text.slice(0, at).trim(), artist: text.slice(at + 3).trim() };
}

// type 2 is Discord's "Listening to", which is separate from "Playing".
// Not named "Spotify": the real Spotify status hides any other activity with its name.
export const song = ({ title, artist, cover, length }) => ({
  type: 2,
  name: 'Apple Music',
  details: title,
  state: artist,
  assets: { large_image: cover },
  length,
});

// Discord numbers its pipes 0-9, one per running client.
async function openPipe(prefix) {
  for (let i = 0; i < 10; i++) {
    const socket = net.connect(prefix + i);
    try {
      await once(socket, 'connect');
      return socket;
    } catch {}
  }
  throw new Error('Could not reach Discord. Is the desktop app running?');
}

// An activity with a length in ms gets a progress bar, which starts again when it ends.
// Discord ties the activity to this connection, so this only returns by throwing.
// shortcut: Windows pipe path only, add the Unix socket path when macOS/Linux is needed.
export async function showActivity(clientId, { length, ...activity }, onShown, prefix = '\\\\.\\pipe\\discord-ipc-') {
  const socket = await openPipe(prefix);
  const send = (op, payload) => {
    const body = Buffer.from(JSON.stringify(payload));
    const header = Buffer.alloc(8);
    header.writeUInt32LE(op, 0);
    header.writeUInt32LE(body.length, 4);
    socket.write(Buffer.concat([header, body]));
  };

  let shown = false;
  let repeat;
  const start = () => {
    const now = Date.now();
    const timestamps = { start: now, end: length && now + length };
    send(1, { cmd: 'SET_ACTIVITY', nonce: randomUUID(), args: { pid: process.pid, activity: { ...activity, timestamps } } });
    if (length) repeat = setTimeout(start, length);
  };

  socket.on('close', () => clearTimeout(repeat));
  send(0, { v: 1, client_id: clientId });
  let buffer = Buffer.alloc(0);
  for await (const chunk of socket) {
    buffer = Buffer.concat([buffer, chunk]);
    while (buffer.length >= 8 && buffer.length >= 8 + buffer.readUInt32LE(4)) {
      const op = buffer.readUInt32LE(0);
      const end = 8 + buffer.readUInt32LE(4);
      const msg = JSON.parse(buffer.subarray(8, end));
      buffer = buffer.subarray(end);

      if (op === 3) send(4, msg); // ping -> pong
      else if (op === 2 || msg.evt === 'ERROR') throw new Error(`Discord refused: ${msg.message ?? msg.data?.message}`);
      else if (msg.evt === 'READY') start();
      else if (msg.cmd === 'SET_ACTIVITY' && !shown) {
        shown = true;
        onShown();
      }
    }
  }
  throw new Error('Discord closed the connection, so the status is gone.');
}
