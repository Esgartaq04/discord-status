# discord-status

Show a fake activity on your Discord profile: a game you are not playing, a song you are not
listening to, a crypto coin you are not mining, or a file you are not editing in VS Code.
Nothing has to be installed or connected, and it never asks for your Discord password or token.

Needs Windows, Node 22+ and the Discord desktop app open.

## Setup

Run these once in PowerShell, from this folder:

```powershell
npm.cmd link
Remove-Item "$(npm.cmd prefix -g)\discord-status.ps1"
```

The second line removes a launcher script that PowerShell blocks by default. The command then uses
`discord-status.cmd`, which npm creates next to it.

Or skip it and use `node cli.mjs` in place of `discord-status`.

## Commands

| Command | What it does |
|---|---|
| `discord-status play` | Search for a game as you type, then show "Playing ..." |
| `discord-status compete` | The same, but shows "Competing in ..." |
| `discord-status listen` | Search for a song as you type, then show "Listening to Apple Music" |
| `discord-status mine` | Search for a crypto coin, then show "Watching Bitcoin being Mined" |
| `discord-status code` | Type a file, then show "Watching VS Code" with that file open |
| `discord-status play <game>` | "Playing Minecraft" |
| `discord-status compete <game>` | "Competing in Minecraft" |
| `discord-status listen <song> - <artist>` | "Listening to Apple Music" with the song, its cover and a progress bar |
| `discord-status mine <coin>` | "Watching Bitcoin being Mined" with the coin's logo |
| `discord-status code <folder>/<file>` | "Watching VS Code", "Working on app.js", "In my-project" |
| `discord-status list` | What you can show |
| `discord-status list <word>` | Search the games |
| `discord-status help` | All commands, with examples |

```powershell
discord-status compete
discord-status play elden ring
discord-status compete minecraft
discord-status listen blinding lights - the weeknd
discord-status mine btc
discord-status code my-project/app.js
discord-status play "baldur's gate 3"
```

The status stays until you press Ctrl+C. Put double quotes around names with an apostrophe or symbols.

## Good to know

- **Playing a real game?** It can cover `play`. Use `compete`, which can show alongside it.
- **Software or a game that is not in the list:** create an application with that name at
  https://discord.com/developers/applications and run `discord-status play --id <its application ID>`.
- **Song covers** come from Apple's iTunes search, which receives what you type for `listen`.
  It allows about 20 searches a minute. A song it does not have can still be shown with
  `discord-status listen <song> - <artist>`, with a music note as its cover. Include the artist for better matches.
- **Coins** are the 250 biggest from CoinGecko, by name or ticker. It only sees a request for the whole list.
- **Real Spotify playing too?** Both show. The fake song says "Apple Music" because Discord hides a second "Spotify".
- **Code** files do not have to exist, and nothing on your PC is read. The icon follows the file name, using the
  icons of the open source [VSCord](https://github.com/leonardssh/vscord) extension.
- **Only four openings are possible:** Discord allows Playing, Listening to, Watching and Competing in, nothing custom.
- **Slow to start?** After several quick restarts, Discord can take up to 30 seconds to answer.
- **Nothing shows up?** Turn on activity sharing in Discord's settings.

## Tests

```powershell
npm.cmd test
```
