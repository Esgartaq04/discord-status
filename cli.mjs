#!/usr/bin/env node
import { parseArgs } from 'node:util';
import { findCover } from './covers.mjs';
import { findGame, showActivity, song } from './discord.mjs';

// Any listed application can carry a song; the song's cover replaces its picture.
const SONG_APPLICATION = '406638244835622912';

const usage = `Usage:
  discord-status <game>              e.g. discord-status elden ring
  discord-status --id <application>  anything else, using your own Discord application ID
  discord-status --song <title> [--artist <name>]   "Listening to Spotify"

The status stays until you press Ctrl+C.`;

try {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      id: { type: 'string' },
      song: { type: 'string' },
      artist: { type: 'string' },
      help: { type: 'boolean', short: 'h' },
    },
  });
  const query = positionals.join(' ').trim();

  if (values.help) {
    console.log(usage);
  } else if ([query, values.id, values.song].filter(Boolean).length !== 1 || (values.artist && !values.song)) {
    throw new Error(usage);
  } else if (values.song) {
    const cover = await findCover(values.song, values.artist);
    await showActivity(SONG_APPLICATION, song(values.song, values.artist, cover), () =>
      console.log(`Now listening to: ${values.song}. Press Ctrl+C to stop.`),
    );
  } else {
    let id = values.id;
    let label = `application ${id}`;
    if (!id) {
      const res = await fetch('https://discord.com/api/v9/applications/detectable');
      if (!res.ok) throw new Error(`Could not get Discord's game list (HTTP ${res.status}).`);
      const { game, suggestions } = findGame(await res.json(), query);
      if (!game) {
        throw new Error(
          `"${query}" is not in Discord's game list.\n` +
            (suggestions.length
              ? `Did you mean:\n  ${suggestions.join('\n  ')}`
              : 'Create an application with that name at https://discord.com/developers/applications\nand run: discord-status --id <its application ID>'),
        );
      }
      ({ id, name: label } = game);
    }
    await showActivity(id, { type: 0 }, () =>
      console.log(`Discord accepted: ${label}. A real game may cover it. Press Ctrl+C to stop.`),
    );
  }
} catch (err) {
  console.error(err.message);
  process.exitCode = 1;
}
