use crate::discord::{Activity, Kind};
use crate::net::{get_json, NetError};
use crate::picker::{fold, Named};
use serde::Deserialize;
use serde_json::json;

const GENERIC_COVER: &str = "https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/72x72/1f3b5.png";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Song {
    pub name: String,
    pub title: String,
    pub artist: Option<String>,
    pub cover: String,
    pub length: Option<u64>,
}

impl Named for Song {
    fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Track {
    track_name: String,
    artist_name: String,
    artwork_url100: Option<String>,
    track_time_millis: Option<u64>,
}

#[derive(Deserialize)]
struct Tracks {
    results: Vec<Track>,
}

impl From<&Track> for Song {
    fn from(track: &Track) -> Self {
        let cover = track
            .artwork_url100
            .as_ref()
            .map(|url| url.replace("100x100", "512x512"));
        Song {
            name: format!("{} - {}", track.track_name, track.artist_name),
            title: track.track_name.clone(),
            artist: Some(track.artist_name.clone()),
            cover: cover.unwrap_or_else(|| GENERIC_COVER.into()),
            length: track.track_time_millis,
        }
    }
}

/// "song - artist", split at the last dash because titles can contain one ("Song - Remix - Artist").
pub fn split_song(text: &str) -> (&str, Option<&str>) {
    match text.rsplit_once(" - ") {
        Some((title, artist)) => (title.trim(), Some(artist.trim())),
        None => (text, None),
    }
}

// The top search hit is often a cover version or an unrelated song, so require title and artist to match.
fn pick_track<'a>(tracks: &'a [Track], title: &str, artist: Option<&str>) -> Option<&'a Track> {
    let (title, artist) = (fold(title), fold(artist.unwrap_or_default()));
    let matches = |track: &&Track| {
        track.artwork_url100.is_some()
            && fold(&track.track_name).contains(&title)
            && fold(&track.artist_name).contains(&artist)
    };
    let exact = tracks
        .iter()
        .filter(matches)
        .find(|track| fold(&track.track_name) == title);
    exact.or_else(|| tracks.iter().find(matches))
}

fn fetch_songs(term: &str) -> Result<Vec<Track>, NetError> {
    let query = [("term", term), ("entity", "song"), ("limit", "50")];
    get_json::<Tracks>("https://itunes.apple.com/search", &query, 5).map(|found| found.results)
}

fn to_songs(tracks: &[Track], limit: usize) -> Vec<Song> {
    let mut songs: Vec<Song> = Vec::new();
    for song in tracks.iter().map(Song::from) {
        // the same song is often listed once per album
        if songs.len() < limit && !songs.iter().any(|known| known.name == song.name) {
            songs.push(song);
        }
    }
    songs
}

pub fn search_songs(query: &str, limit: usize) -> Result<Vec<Song>, String> {
    match fetch_songs(query) {
        Ok(tracks) => Ok(to_songs(&tracks, limit)),
        Err(NetError::Status(status)) => Err(format!(
            "Apple's song search is not answering (HTTP {status}). Wait a minute and try again."
        )),
        Err(NetError::Unreachable) => Err("Could not reach Apple's song search.".into()),
    }
}

/// Corrects what was typed when Apple has the song. Otherwise keeps it, with a generic cover.
pub fn find_song(title: &str, artist: Option<&str>) -> Song {
    let term = format!("{title} {}", artist.unwrap_or_default());
    let tracks = fetch_songs(term.trim()).unwrap_or_default(); // a missing picture should not stop the status
    pick_track(&tracks, title, artist)
        .map(Song::from)
        .unwrap_or_else(|| Song {
            title: title.into(),
            artist: artist.map(Into::into),
            cover: GENERIC_COVER.into(),
            ..Song::default()
        })
}

// Not named "Spotify": the real Spotify status hides any other activity with its name.
pub fn listening(song: &Song) -> Activity {
    Activity {
        kind: Kind::Listening,
        fields: json!({
            "name": "Apple Music",
            "details": song.title,
            "state": song.artist,
            "assets": { "large_image": song.cover },
        }),
        length: song.length,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(name: &str, artist: &str, n: u64) -> Track {
        Track {
            track_name: name.into(),
            artist_name: artist.into(),
            artwork_url100: Some(format!("https://img/{n}/100x100bb.jpg")),
            track_time_millis: Some(n * 1000),
        }
    }

    fn tracks() -> Vec<Track> {
        vec![
            track("Halo", "Rockabye Baby!", 1),
            track("Halo (Live)", "Beyoncé", 2),
            track("Halo", "Beyoncé", 3),
        ]
    }

    #[test]
    fn picks_by_title_and_artist_preferring_the_exact_title() {
        let tracks = tracks();
        let length = |title, artist| pick_track(&tracks, title, artist).and_then(|t| t.track_time_millis);
        assert_eq!(length("halo", Some("beyonce")), Some(3000));
        assert_eq!(length("Halo (Live)", Some("Beyoncé")), Some(2000));
        assert_eq!(length("Halo", None), Some(1000));
        assert_eq!(length("Halo", Some("Adele")), None);
    }

    #[test]
    fn lists_each_song_once_with_its_own_cover() {
        let mut tracks = tracks();
        tracks.push(track("Halo", "Beyoncé", 9));
        let songs = to_songs(&tracks, 8);
        let names: Vec<_> = songs.iter().map(|song| song.name.as_str()).collect();
        assert_eq!(
            names,
            ["Halo - Rockabye Baby!", "Halo (Live) - Beyoncé", "Halo - Beyoncé"]
        );
        assert_eq!(songs[2].cover, "https://img/3/512x512bb.jpg");
    }

    #[test]
    fn splits_the_artist_at_the_last_dash() {
        assert_eq!(
            split_song("blinding lights - the weeknd"),
            ("blinding lights", Some("the weeknd"))
        );
        assert_eq!(split_song("Song - Remix - Artist"), ("Song - Remix", Some("Artist")));
        assert_eq!(split_song("Anti-Hero"), ("Anti-Hero", None));
    }
}
