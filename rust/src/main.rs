mod code;
mod coins;
mod covers;
mod discord;
mod net;
mod picker;

use discord::{Activity, Event, Kind};
use net::{get_json, NetError};
use picker::{find, pick, searcher, Named, Source};
use serde::Deserialize;
use serde_json::json;
use std::convert::Infallible;
use std::io::{stdin, stdout, IsTerminal};
use std::process::ExitCode;

// Any listed application can carry a song; the cover replaces its picture.
const CARRIER_APPLICATION: &str = "406638244835622912";

// Not the application the real VS Code extensions use (383226320970055681), so the two do not clash.
const CODE_APPLICATION: &str = "443156075399872522";

const POPULAR: [&str; 15] = [
    "Minecraft",
    "Fortnite",
    "Roblox",
    "VALORANT",
    "League of Legends",
    "Elden Ring",
    "Counter-Strike 2",
    "Rocket League",
    "Among Us",
    "Terraria",
    "Stardew Valley",
    "Apex Legends",
    "Hollow Knight",
    "The Sims 4",
    "Cyberpunk 2077",
];

const HELP: &str = r#"Show a fake activity on your Discord profile.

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
https://discord.com/developers/applications and run: discord-status play --id <its application ID>"#;

/// Errors are messages for the user.
type Outcome = Result<(), String>;

#[derive(Clone, Deserialize)]
struct Game {
    id: String,
    name: String,
    #[serde(default)]
    aliases: Vec<String>,
    icon_hash: Option<String>,
    executables: Option<Vec<serde::de::IgnoredAny>>,
}

impl Named for Game {
    fn name(&self) -> &str {
        &self.name
    }
    fn aliases(&self) -> &[String] {
        &self.aliases
    }
}

fn get_games() -> Result<Vec<Game>, String> {
    get_json("https://discord.com/api/v9/applications/detectable", &[], 60).map_err(|err| match err {
        NetError::Status(status) => format!("Could not get Discord's game list (HTTP {status})."),
        NetError::Unreachable => "Could not get Discord's game list. Are you online?".into(),
    })
}

/// Discord shows one status per application, so each coin borrows its own, by its place in the coin list.
/// Only applications without an icon or a program Discord can detect, so no real game clashes with a coin.
fn coin_application(games: &[Game], place: usize) -> Option<&str> {
    let spare = |game: &&Game| game.icon_hash.is_none() && game.executables.as_ref().is_none_or(Vec::is_empty);
    games.iter().filter(spare).nth(place).map(|game| game.id.as_str())
}

/// Unique names that contain the text.
fn names_with<'a>(games: &'a [Game], text: &str) -> Vec<&'a str> {
    let text = text.to_lowercase();
    let mut seen = std::collections::HashSet::new();
    let names = games.iter().map(|game| game.name.as_str());
    names
        .filter(|name| name.to_lowercase().contains(&text) && seen.insert(*name))
        .collect()
}

fn interactive() -> bool {
    stdin().is_terminal() && stdout().is_terminal()
}

/// Live search over items that are already loaded.
fn pick_from<T: Named + Clone + Send + 'static>(label: &str, first: Vec<T>, items: &[T]) -> Result<Option<T>, String> {
    let search = searcher(items);
    let source = Source::Instant(Box::new(move |query: &str, limit| {
        search(query, limit).into_iter().cloned().collect()
    }));
    pick(label, first, source).map_err(|err| err.to_string())
}

fn show(id: &str, activity: &Activity, message: &str) -> Result<Infallible, String> {
    let mut connection = discord::connect()?;
    discord::show_activity(&mut connection, id, activity, |event| match event {
        // Discord delays its answer by 10-20 seconds after many quick restarts of the same application.
        Event::Slow => println!("Waiting for Discord. It can take up to 30 seconds after several quick restarts..."),
        Event::Accepted => println!("Discord accepted: {message}"),
    })
}

fn show_game(verb: &str, kind: Kind, query: &str, id: Option<String>) -> Outcome {
    let (id, name) = match (id, query) {
        (Some(_), query) if !query.is_empty() => return Err("Use a game name or --id, not both.".into()),
        (Some(id), _) => (id.clone(), format!("application {id}")),
        (None, "") if !interactive() => return Err(format!("Which game? Try: discord-status {verb} minecraft")),
        (None, "") => {
            println!("Loading games...");
            let games = get_games()?;
            let popular = POPULAR
                .iter()
                .take(8)
                .filter_map(|name| find(&games, name).cloned())
                .collect();
            let Some(game) = pick_from("Which game? ", popular, &games)? else {
                return Ok(());
            };
            (game.id, game.name)
        }
        (None, query) => {
            let games = get_games()?;
            let Some(game) = find(&games, query) else {
                let similar = names_with(&games, query);
                let advice = if similar.is_empty() {
                    "Search with \"discord-status list <word>\", or see \"discord-status help\" to add your own.".into()
                } else {
                    format!("Did you mean:\n  {}", similar[..similar.len().min(10)].join("\n  "))
                };
                return Err(format!("\"{query}\" is not in Discord's game list.\n{advice}"));
            };
            (game.id.clone(), game.name.clone())
        }
    };
    let note = match kind {
        Kind::Playing => "\nPlaying a real game too? It may cover this one; use \"compete\" instead.",
        _ => "",
    };
    let activity = Activity {
        kind,
        fields: json!({}),
        length: None,
    };
    match show(&id, &activity, &format!("{name}. Press Ctrl+C to stop.{note}"))? {}
}

fn listen(query: &str) -> Outcome {
    let song = if !query.is_empty() {
        let (title, artist) = covers::split_song(query);
        covers::find_song(title, artist)
    } else if interactive() {
        let picked =
            pick("Which song? ", vec![], Source::Online(covers::search_songs)).map_err(|err| err.to_string())?;
        let Some(song) = picked else { return Ok(()) };
        song
    } else {
        return Err("Which song? Try: discord-status listen blinding lights - the weeknd".into());
    };
    let by = song
        .artist
        .as_ref()
        .map(|artist| format!(" by {artist}"))
        .unwrap_or_default();
    let message = format!("{}{by}. Press Ctrl+C to stop.", song.title);
    match show(CARRIER_APPLICATION, &covers::listening(&song), &message)? {}
}

fn mine(query: &str) -> Outcome {
    if query.is_empty() && !interactive() {
        return Err("Which coin? Try: discord-status mine bitcoin".into());
    }
    if query.is_empty() {
        println!("Loading coins...");
    }
    let coins = coins::get_coins()?;
    let games = get_games()?;
    let coin = if query.is_empty() {
        let Some(coin) = pick_from("Which coin? ", coins.clone(), &coins)? else {
            return Ok(());
        };
        coin
    } else if let Some(coin) = find(&coins, query) {
        coin.clone()
    } else {
        let similar: Vec<_> = searcher(&coins)(query, 8)
            .iter()
            .map(|coin| coin.name.as_str())
            .collect();
        let advice = if similar.is_empty() {
            String::new()
        } else {
            format!("\nDid you mean:\n  {}", similar.join("\n  "))
        };
        return Err(format!("\"{query}\" is not one of the 250 biggest coins.{advice}"));
    };
    let message = format!("Watching {} being Mined. Press Ctrl+C to stop.", coin.name);
    let place = coins.iter().position(|other| *other == coin);
    let id = place.and_then(|place| coin_application(&games, place));
    match show(id.unwrap_or(CARRIER_APPLICATION), &coins::mining(&coin), &message)? {}
}

fn code(query: &str) -> Outcome {
    let file = if let Some(file) = code::split_path(query) {
        file
    } else if interactive() {
        let example = code::split_path("my-project/app.js").into_iter().collect();
        let preview = Source::Instant(Box::new(|path: &str, _| code::split_path(path).into_iter().collect()));
        let Some(file) = pick("Which folder/file? ", example, preview).map_err(|err| err.to_string())? else {
            return Ok(());
        };
        file
    } else {
        return Err("Which file? Try: discord-status code my-project/app.js".into());
    };
    let activity = code::coding(&file, &code::find_icon(&file.file));
    match show(
        CODE_APPLICATION,
        &activity,
        &format!("{}. Press Ctrl+C to stop.", file.name),
    )? {}
}

fn list(query: &str) -> Outcome {
    let games = get_games()?;
    if query.is_empty() {
        println!(
            r#"Games, with "play" or "compete" ({} available). Some popular ones:
  {}

Search the rest with: discord-status list <word>

Songs, with "listen": any song and artist. The cover is found for you, or a music note is shown.

Crypto, with "mine": the 250 biggest coins, by name or ticker.

Coding, with "code": any folder and file name. They do not have to exist."#,
            games.len(),
            POPULAR.join("\n  ")
        );
        return Ok(());
    }
    let names = names_with(&games, query);
    if names.is_empty() {
        return Err(format!("No games found for \"{query}\"."));
    }
    println!("{}", names[..names.len().min(30)].join("\n"));
    if names.len() > 30 {
        println!("...and {} more. Add another word to narrow it down.", names.len() - 30);
    }
    Ok(())
}

fn run(args: Vec<String>) -> Outcome {
    let (mut words, mut id, mut args) = (Vec::new(), None, args.into_iter());
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            words = vec!["help".into()];
            break;
        } else if arg == "--id" {
            id = Some(args.next().ok_or("--id needs an application ID.")?);
        } else if let Some(value) = arg.strip_prefix("--id=") {
            id = Some(value.into());
        } else if arg.starts_with('-') && arg.len() > 1 {
            return Err(format!("Unknown option {arg}. See: discord-status help"));
        } else {
            words.push(arg);
        }
    }
    let command = if words.is_empty() {
        "help".into()
    } else {
        words.remove(0)
    };
    let query = words.join(" ");
    let query = query.trim();
    match command.as_str() {
        "help" => {
            println!("{HELP}");
            Ok(())
        }
        "play" => show_game("play", Kind::Playing, query, id),
        "compete" => show_game("compete", Kind::Competing, query, id),
        "listen" => listen(query),
        "mine" => mine(query),
        "code" => code(query),
        "list" => list(query),
        _ => Err(format!(
            "Unknown command \"{command}\". Did you mean: discord-status play {}\nSee all commands with: discord-status help",
            format!("{command} {query}").trim()
        )),
    }
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_coin_gets_its_own_application() {
        let games: Vec<Game> = serde_json::from_value(json!([
            { "id": "1", "name": "a", "icon_hash": "x", "executables": [] },
            { "id": "2", "name": "b", "icon_hash": null, "executables": [{ "name": "game.exe" }] },
            { "id": "3", "name": "c", "icon_hash": null, "executables": [] },
            { "id": "4", "name": "d" },
        ]))
        .unwrap();
        assert_eq!(coin_application(&games, 0), Some("3"));
        assert_eq!(coin_application(&games, 1), Some("4"));
        assert_eq!(coin_application(&games, 2), None);
    }

    #[test]
    fn explains_bad_commands() {
        let error = |args: &[&str]| run(args.iter().map(|arg| arg.to_string()).collect()).unwrap_err();
        assert!(error(&["minecraft"]).contains("play minecraft"));
        assert!(error(&["play", "x", "--id", "1"]).contains("not both"));
        assert!(error(&["play", "--id"]).contains("needs an application ID"));
        assert!(error(&["--song", "x"]).contains("Unknown option --song"));
    }
}
