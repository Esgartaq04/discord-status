# discord-status

Show a fake activity on your Discord profile: a game you are not playing, a song you are not
listening to, a crypto coin you are not mining, or a file you are not editing in VS Code.

The game or app does not have to be installed, and the tool never asks for your Discord password or token.
It works through the Discord app that is already open on your PC. See [what it connects to](#what-it-connects-to).

## Two versions

Both have the same commands and behave the same. Pick one.

| Folder | What you need | What you get |
|---|---|---|
| [`rust`](rust) | Docker or Rust, only to build it | One `.exe` that runs on its own. Also runs on Linux with Docker |
| [`javascript`](javascript) | [Node.js](https://nodejs.org) 22 or newer | Runs straight away, nothing to build. Windows only |

Either way, keep the Discord desktop app open. Start by downloading the project:

```powershell
git clone https://github.com/Esgartaq04/discord-status.git
cd discord-status
```

### Rust on Windows

Build it with [Docker](https://www.docker.com):

```powershell
cd rust
docker build --target exe --output . .
.\discord-status.exe help
```

To use `discord-status` from any folder, copy it to one that Windows already searches:

```powershell
Copy-Item discord-status.exe "$env:LOCALAPPDATA\Microsoft\WindowsApps"
```

With [Rust](https://rustup.rs) instead of Docker, `cargo install --path .` does both steps.

A container on Windows cannot show a status itself. Discord listens on a Windows named pipe, which Linux
containers cannot open, so Docker only builds the program there.

### Rust on Linux, with Docker

```sh
cd rust
docker build -t discord-status .
docker run --rm -it --init -v "$XDG_RUNTIME_DIR/discord-ipc-0:/tmp/discord-ipc-0" discord-status compete minecraft
```

`-v` lets the container reach your Discord app, and `--init` makes Ctrl+C work. This has been tested against a
stand-in for Discord, not the real Linux app.

### JavaScript on Windows

```powershell
cd javascript
node cli.mjs help
```

To use `discord-status` from any folder, install the command:

```powershell
npm.cmd link
Remove-Item "$(npm.cmd prefix -g)\discord-status.ps1"
```

The last line removes a launcher script that PowerShell blocks by default. If you run `npm.cmd link` again,
repeat it. Install the command from only one version, or Windows uses whichever it finds first.

## Commands

| Command | What Discord shows |
|---|---|
| `play <game>` | **Playing** Minecraft |
| `compete <game>` | **Competing in** Minecraft |
| `listen <song> - <artist>` | **Listening to** Apple Music, with the song, artist, cover and a progress bar |
| `mine <coin>` | **Watching** Bitcoin being Mined, with the coin's logo |
| `code <folder>/<file>` | **Watching** VS Code, "Working on app.js", "In my-project", with the language's icon |

| Command | What it does |
|---|---|
| `list` | Explains what you can show, with some popular games |
| `list <word>` | Searches the games |
| `help` | Shows all commands, with examples |

```powershell
discord-status play elden ring
discord-status compete minecraft
discord-status listen blinding lights - the weeknd
discord-status mine btc
discord-status code my-project/app.js
```

The status stays until you press Ctrl+C. Put double quotes around names with an apostrophe or symbols,
like `discord-status play "baldur's gate 3"`.

### Live search

Leave out the name to search as you type:

```
> discord-status compete

Which game? minecarft
> Minecraft
  Starminer
  Near Mint
Up/down to move, Enter to choose, Esc to cancel
```

- `play`, `compete` and `mine` forgive typos, accents and punctuation.
- `listen` searches Apple's catalogue shortly after you stop typing.
- `code` has nothing to search, so it shows a preview of what you type.

## Good to know

- **Playing a real game?** It can cover `play`. Use `compete`, which can show alongside it.
- **A game or software that is not in the list:** create an application with that name at
  https://discord.com/developers/applications and run `discord-status play --id <its application ID>`.
  `--id` works with `compete` too.
- **Songs:** include the artist, or you may get another artist's version. A song Apple does not have still shows
  when you type it out, with a music note as its cover and no progress bar.
- **Coins:** the 250 biggest, by name or ticker. It is only a status, nothing is mined. Each coin has its own
  Discord ID, so you can run `mine` in several windows to show more than one.
- **Files** do not have to exist, and the tool never reads yours. Only the last folder of a longer path is shown.
- **Why "Apple Music" and "VS Code"?** The real Spotify status hides any other one named "Spotify", and a real
  VS Code extension's "Visual Studio Code" status can clash the same way.
- **Custom wording:** Discord only allows Playing, Listening to, Watching and Competing in.

## Troubleshooting

- **Nothing shows up:** turn on activity sharing in Discord's settings. "Discord accepted" means Discord received the
  status, but it can still show another one instead.
- **"Waiting for Discord":** after several quick restarts, Discord can take up to 30 seconds to answer. Leave it running.
- **"Could not reach Discord":** open the desktop app. Discord in a browser does not work.
- **The song search stops answering:** Apple allows about 20 searches a minute. Wait a minute and try again.

## What it connects to

| Service | Used for | What it receives |
|---|---|---|
| Discord | The status, and the list of games | The status you choose |
| Apple iTunes search | Songs, covers and lengths | What you type for `listen` |
| CoinGecko | Coin names and logos | A request for the whole list, not the coin you pick |
| GitHub | File icons for `code` | A request for the icon table, not your file name |

## Development

Run the tests from the version's folder. A change to how the tool behaves belongs in both.

| Version | Tests |
|---|---|
| Rust | `cargo test`, or `docker build --target test .` without installing Rust |
| JavaScript | `npm.cmd test` |

File icons come from the open source [VSCord](https://github.com/leonardssh/vscord) extension (MIT).

## License

[MIT](LICENSE)
