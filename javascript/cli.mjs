#!/usr/bin/env node
import { parseArgs } from 'node:util';
import { coding, findIcon, splitPath } from './code.mjs';
import { coinApplication, getCoins, mining } from './coins.mjs';
import { findDetails, searchSongs } from './covers.mjs';
import { findGame, showActivity, song, splitSong } from './discord.mjs';
import { gameSearch, pick } from './picker.mjs';

// Any listed application can carry a song; the cover replaces its picture.
const CARRIER_APPLICATION = '406638244835622912';

// Not the application the real VS Code extensions use (383226320970055681), so the two do not clash.
const CODE_APPLICATION = '443156075399872522';

const interactive = process.stdin.isTTY && process.stdout.isTTY;

const POPULAR = [
  'Minecraft', 'Fortnite', 'Roblox', 'VALORANT', 'League of Legends', 'Elden Ring', 'Counter-Strike 2', 'Rocket League',
  'Among Us', 'Terraria', 'Stardew Valley', 'Apex Legends', 'Hollow Knight', 'The Sims 4', 'Cyberpunk 2077',
];

const help = `Show a fake activity on your Discord profile.

Commands:
  play                      search for a game as you type, then show "Playing ..."
  compete                   the same, but shows "Competing in ..."
  listen                    search for a song, then show "Listening to Apple Music"
  mine                      search for a crypto coin, then show "Watching Bitcoin being Mined"
  code                      type a file, then show "Watching VS Code" with that file open
  play <game>               "Playing Minecraft"
  compete <game>            "Competing in Minecraft", shows even while you play a real game
  listen <song> - <artist>  "Listening to Apple Music" with the song and its cover
  mine <coin>               "Watching Bitcoin being Mined" with the logo, e.g. mine btc
  code <folder>/<file>      "Working on app.js", "In my-project"
  list                      what you can show
  list <word>               search the games, e.g. list mario
  help                      this screen

Examples:
  discord-status compete
  discord-status play elden ring
  discord-status compete minecraft
  discord-status listen blinding lights - the weeknd
  discord-status mine bitcoin
  discord-status code my-project/app.js

The status stays until you press Ctrl+C. Keep the Discord desktop app open.
Put "quotes" around a name with an apostrophe or symbols, e.g. play "baldur's gate 3".

Not in the list? Create an application with that name at
https://discord.com/developers/applications and run: discord-status play --id <its application ID>`;

async function getGames() {
  const res = await fetch('https://discord.com/api/v9/applications/detectable');
  if (!res.ok) throw new Error(`Could not get Discord's game list (HTTP ${res.status}).`);
  return res.json();
}

// Discord delays its answer by 10-20 seconds after many quick restarts of the same application.
async function show(id, activity, message) {
  const slow = setTimeout(() => console.log('Waiting for Discord. It can take up to 30 seconds after several quick restarts...'), 3000);
  try {
    await showActivity(id, activity, () => {
      clearTimeout(slow);
      console.log(message);
    });
  } finally {
    clearTimeout(slow);
  }
}

async function showGame(verb, type, query, id) {
  if (query && id) throw new Error('Use a game name or --id, not both.');
  if (!query && !id && !interactive) throw new Error(`Which game? Try: discord-status ${verb} minecraft`);
  let name = `application ${id}`;
  if (!query && !id) {
    console.log('Loading games...');
    const games = await getGames();
    const popular = POPULAR.slice(0, 8).map((n) => findGame(games, n).game).filter(Boolean);
    const game = await pick('Which game? ', popular, gameSearch(games));
    if (!game) return;
    ({ id, name } = game);
  } else if (!id) {
    const { game, suggestions } = findGame(await getGames(), query);
    if (!game) {
      throw new Error(
        `"${query}" is not in Discord's game list.\n` +
          (suggestions.length
            ? `Did you mean:\n  ${suggestions.slice(0, 10).join('\n  ')}`
            : 'Search with "discord-status list <word>", or see "discord-status help" to add your own.'),
      );
    }
    ({ id, name } = game);
  }
  const note = type === 0 ? '\nPlaying a real game too? It may cover this one; use "compete" instead.' : '';
  await show(id, { type }, `Discord accepted: ${name}. Press Ctrl+C to stop.${note}`);
}

async function listen(query) {
  if (!query && !interactive) throw new Error('Which song? Try: discord-status listen blinding lights - the weeknd');
  const typed = splitSong(query);
  const details = query ? await findDetails(typed.title, typed.artist) : await pick('Which song? ', [], searchSongs);
  if (!details) return;
  const { title, artist } = details;
  await show(
    CARRIER_APPLICATION,
    song(details),
    `Discord accepted: ${title}${artist ? ` by ${artist}` : ''}. Press Ctrl+C to stop.`,
  );
}

async function mine(query) {
  if (!query && !interactive) throw new Error('Which coin? Try: discord-status mine bitcoin');
  if (!query) console.log('Loading coins...');
  const [coins, games] = await Promise.all([getCoins(), getGames()]);
  const coin = query ? findGame(coins, query).game : await pick('Which coin? ', coins, gameSearch(coins));
  if (!coin) {
    if (!query) return;
    const similar = gameSearch(coins)(query).map((c) => c.name);
    throw new Error(`"${query}" is not one of the 250 biggest coins.${similar.length ? `\nDid you mean:\n  ${similar.join('\n  ')}` : ''}`);
  }
  const id = coinApplication(games, coins.indexOf(coin)) ?? CARRIER_APPLICATION;
  await show(id, mining(coin), `Discord accepted: Watching ${coin.name} being Mined. Press Ctrl+C to stop.`);
}

async function code(query) {
  if (!query && !interactive) throw new Error('Which file? Try: discord-status code my-project/app.js');
  const preview = (path) => {
    const { file, folder } = splitPath(path);
    return file ? [{ file, folder, name: `Working on ${file}${folder ? `, in ${folder}` : ''}` }] : [];
  };
  const [typed] = preview(query);
  const picked = typed ?? (await pick('Which folder/file? ', preview('my-project/app.js'), preview));
  if (!picked) return;
  await show(CODE_APPLICATION, coding(picked, await findIcon(picked.file)), `Discord accepted: ${picked.name}. Press Ctrl+C to stop.`);
}

async function list(query) {
  const games = await getGames();
  if (!query) {
    console.log(`Games, with "play" or "compete" (${games.length.toLocaleString('en')} available). Some popular ones:
  ${POPULAR.join('\n  ')}

Search the rest with: discord-status list <word>

Songs, with "listen": any song and artist. The cover is found for you, or a music note is shown.

Crypto, with "mine": the 250 biggest coins, by name or ticker.

Coding, with "code": any folder and file name. They do not have to exist.`);
    return;
  }
  const { suggestions } = findGame(games, query);
  if (!suggestions.length) throw new Error(`No games found for "${query}".`);
  console.log(suggestions.slice(0, 30).join('\n'));
  if (suggestions.length > 30) console.log(`...and ${suggestions.length - 30} more. Add another word to narrow it down.`);
}

try {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: { id: { type: 'string' }, help: { type: 'boolean', short: 'h' } },
  });
  const [command = 'help', ...rest] = positionals;
  const query = rest.join(' ').trim();

  if (values.help || command === 'help') console.log(help);
  else if (command === 'play') await showGame('play', 0, query, values.id);
  else if (command === 'compete') await showGame('compete', 5, query, values.id);
  else if (command === 'listen') await listen(query);
  else if (command === 'mine') await mine(query);
  else if (command === 'code') await code(query);
  else if (command === 'list') await list(query);
  else throw new Error(`Unknown command "${command}". Did you mean: discord-status play ${positionals.join(' ')}\nSee all commands with: discord-status help`);
} catch (err) {
  console.error(err.message);
  process.exitCode = 1;
}
