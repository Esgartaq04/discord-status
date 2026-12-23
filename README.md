# discord-status

Show a fake activity on your Discord profile: a game you are not playing, or a song you are not listening to.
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
| `discord-status play <game>` | "Playing Minecraft" |
| `discord-status compete <game>` | "Competing in Minecraft" |
| `discord-status listen <song> - <artist>` | "Listening to Spotify" with the song and its cover |
| `discord-status list` | What you can show |
| `discord-status list <word>` | Search the games |
| `discord-status help` | All commands, with examples |

```powershell
discord-status compete
discord-status play elden ring
discord-status compete minecraft
discord-status listen blinding lights - the weeknd
discord-status play "baldur's gate 3"
```

The status stays until you press Ctrl+C. Put double quotes around names with an apostrophe or symbols.

## Good to know

- **Playing a real game?** It can cover `play`. Use `compete`, which can show alongside it.
- **Software or a game that is not in the list:** create an application with that name at
  https://discord.com/developers/applications and run `discord-status play --id <its application ID>`.
- **Song covers** come from Apple's iTunes search, which receives the title and artist you type.
  Without a match, a music note is shown. Include the artist for better matches.
- **Nothing shows up?** Turn on activity sharing in Discord's settings.

## Tests

```powershell
npm.cmd test
```
