# discord-status

Show a game or software as your Discord activity without having it installed or running.
Needs Windows, Node 22+ and the Discord desktop app open.

```powershell
npm link                      # once, from this folder
discord-status elden ring     # any game Discord knows
discord-status --id 1234567   # anything else
discord-status --song "Blinding Lights" --artist "The Weeknd"   # Listening to Spotify
```

The status stays until you press Ctrl+C.

For software that is not in Discord's game list, create an application with the name you want at
https://discord.com/developers/applications and pass its Application ID with `--id`.

A game you are really playing can cover a fake game. A song is a separate kind of activity.

Cover art comes from Apple's iTunes search, which receives the title and artist you type.
Without a match, a generic music note is shown. Add `--artist` for better matches.

If nothing shows up, turn on activity sharing in Discord's settings, under Activity Privacy.
