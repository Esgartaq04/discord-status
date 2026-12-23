use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, SetAttribute, SetForegroundColor};
use crossterm::terminal::{self, Clear, ClearType, DisableLineWrap, EnableLineWrap};
use crossterm::{cursor, queue};
use std::io::{self, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

pub trait Named {
    fn name(&self) -> &str;
    fn aliases(&self) -> &[String] {
        &[]
    }
}

/// Ignores case and accents, so "beyonce" matches "Beyoncé".
pub fn fold(text: &str) -> String {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

fn plain(text: &str) -> String {
    let kept: String = fold(text)
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ')
        .collect();
    kept.trim().to_string()
}

/// Exact name first, then exact alias, ignoring case.
pub fn find<'a, T: Named>(items: &'a [T], query: &str) -> Option<&'a T> {
    let query = query.to_lowercase();
    let by_name = items.iter().find(|item| item.name().to_lowercase() == query);
    by_name.or_else(|| {
        items
            .iter()
            .find(|item| item.aliases().iter().any(|alias| alias.to_lowercase() == query))
    })
}

// Higher is better: whole name, start, start of a word, anywhere, all words, then shared letter pairs for typos.
fn score(text: &str, length: usize, query: &str, words: &[&str], pairs: &[String]) -> f64 {
    if text == query {
        return 6.0;
    }
    if text.starts_with(query) {
        return 5.0;
    }
    if text.contains(&format!(" {query}")) {
        return 4.0;
    }
    if text.contains(query) {
        return 3.0;
    }
    if words.iter().all(|word| text.contains(word)) {
        return 2.0;
    }
    let shared = pairs.iter().filter(|pair| text.contains(pair.as_str())).count();
    let similarity = 2.0 * shared as f64 / (pairs.len() + length).saturating_sub(1).max(1) as f64;
    if similarity >= 0.4 {
        similarity
    } else {
        0.0
    }
}

/// Returns a function because the names only need preparing once, not on every key press.
pub fn searcher<'a, T: Named>(items: &'a [T]) -> impl Fn(&str, usize) -> Vec<&'a T> + 'a {
    let entry = |item: &'a T, name: &str| {
        let text = plain(name);
        let length = text.chars().count();
        (item, text, length)
    };
    let index: Vec<(&'a T, String, usize)> = items
        .iter()
        .flat_map(|item| {
            let aliases = item.aliases().iter().map(move |alias| entry(item, alias));
            std::iter::once(entry(item, item.name())).chain(aliases)
        })
        .collect();
    move |query, limit| {
        let query = plain(query);
        if query.is_empty() {
            return vec![];
        }
        let words: Vec<&str> = query.split_whitespace().collect();
        let letters: Vec<char> = query.chars().collect();
        let pairs: Vec<String> = letters.windows(2).map(|pair| pair.iter().collect()).collect();
        let mut ranked: Vec<(f64, usize, &'a T)> = index
            .iter()
            .map(|(item, text, length)| (score(text, *length, &query, &words, &pairs), *length, *item))
            .filter(|(score, ..)| *score > 0.0)
            .collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut best: Vec<&'a T> = vec![];
        for (.., item) in ranked {
            if best.len() == limit {
                break;
            }
            if !best.iter().any(|known| known.name() == item.name()) {
                best.push(item);
            }
        }
        best
    }
}

type Search<'a, T> = dyn Fn(&str, usize) -> Vec<T> + 'a;

pub enum Source<'a, T> {
    Instant(Box<Search<'a, T>>),
    /// Slow searches run on their own thread, after a pause in typing.
    Online(fn(&str, usize) -> Result<Vec<T>, String>),
}

const PAUSE: Duration = Duration::from_millis(400); // Apple allows only about 20 searches a minute

struct Picker<'a, T> {
    label: &'a str,
    initial: Vec<T>,
    source: Source<'a, T>,
    limit: usize,
    query: String,
    selected: usize,
    matches: Vec<T>,
    status: String,
    /// Counts changes to the query, so results for an older one can be dropped.
    version: u64,
    /// While true, the list still belongs to the previous text.
    searching: bool,
    search_at: Option<Instant>,
}

enum Step<T> {
    Continue,
    Finish(Option<T>),
}

impl<'a, T: Named + Clone> Picker<'a, T> {
    fn new(label: &'a str, initial: Vec<T>, source: Source<'a, T>, limit: usize) -> Self {
        let matches = initial.iter().take(limit).cloned().collect();
        Picker {
            label,
            initial,
            source,
            limit,
            query: String::new(),
            selected: 0,
            matches,
            status: String::new(),
            version: 0,
            searching: false,
            search_at: None,
        }
    }

    fn show(&mut self, found: Result<Vec<T>, String>) {
        self.searching = false;
        self.search_at = None;
        self.selected = 0;
        (self.matches, self.status) = match found {
            Ok(items) if items.is_empty() && !self.query.trim().is_empty() => (items, "No matches".into()),
            Ok(items) => (items, String::new()),
            Err(message) => (vec![], message),
        };
    }

    fn update(&mut self) {
        self.version += 1;
        if self.query.trim().is_empty() {
            return self.show(Ok(self.initial.iter().take(self.limit).cloned().collect()));
        }
        match &self.source {
            Source::Instant(search) => {
                let found = search(&self.query, self.limit);
                self.show(Ok(found));
            }
            Source::Online(_) => {
                self.searching = true;
                self.search_at = Some(Instant::now() + PAUSE);
                self.status = "Searching...".into();
            }
        }
    }

    fn on_result(&mut self, version: u64, found: Result<Vec<T>, String>) {
        if version == self.version && self.searching {
            self.show(found);
        }
    }

    fn on_key(&mut self, key: KeyEvent) -> Step<T> {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Esc => return Step::Finish(None),
            KeyCode::Char('c') if control && !alt => return Step::Finish(None),
            KeyCode::Enter if !self.searching => {
                if let Some(chosen) = self.matches.get(self.selected) {
                    return Step::Finish(Some(chosen.clone()));
                }
            }
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = (self.selected + 1).min(self.matches.len().saturating_sub(1)),
            KeyCode::Backspace => {
                self.query.pop();
                self.update();
            }
            // Windows reports AltGr, needed to type characters like @, as Ctrl+Alt.
            KeyCode::Char(c) if control == alt => {
                self.query.push(c);
                self.update();
            }
            _ => {}
        }
        Step::Continue
    }

    fn draw(&self, out: &mut impl Write) -> io::Result<()> {
        // Clear from the prompt down, print, then put the cursor back after what was typed.
        queue!(
            out,
            cursor::MoveToColumn(0),
            Clear(ClearType::FromCursorDown),
            Print(self.label),
            Print(&self.query)
        )?;
        for (i, item) in self.matches.iter().enumerate() {
            if i == self.selected {
                queue!(out, SetForegroundColor(Color::Cyan))?;
            }
            queue!(
                out,
                Print(if i == self.selected { "\r\n> " } else { "\r\n  " }),
                Print(item.name())
            )?;
            queue!(out, SetForegroundColor(Color::Reset))?;
        }
        let hint = "Up/down to move, Enter to choose, Esc to cancel";
        let hint = if self.status.is_empty() { hint } else { &self.status };
        let column = self.label.chars().count() + self.query.chars().count();
        queue!(
            out,
            SetAttribute(Attribute::Dim),
            Print("\r\n"),
            Print(hint),
            SetAttribute(Attribute::Reset),
            cursor::MoveUp(self.matches.len() as u16 + 1),
            cursor::MoveToColumn(column as u16),
        )?;
        out.flush()
    }
}

/// Puts the terminal back to normal, whatever happens.
struct RawTerminal;

impl RawTerminal {
    fn start() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        // No line wrap, so a long name cannot break the redraw.
        queue!(io::stdout(), DisableLineWrap)?;
        Ok(RawTerminal)
    }
}

impl Drop for RawTerminal {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = queue!(
            out,
            cursor::MoveToColumn(0),
            Clear(ClearType::FromCursorDown),
            EnableLineWrap
        );
        let _ = out.flush();
        let _ = terminal::disable_raw_mode();
    }
}

/// Live search in the terminal. Returns the chosen item, or None when cancelled.
pub fn pick<T>(label: &str, initial: Vec<T>, source: Source<T>) -> io::Result<Option<T>>
where
    T: Named + Clone + Send + 'static,
{
    // Leave room for the prompt and the hint, or a short window scrolls the prompt away.
    let rows = terminal::size().map_or(24, |(_, rows)| rows as usize);
    let mut picker = Picker::new(label, initial, source, rows.saturating_sub(2).clamp(1, 8));
    let (sender, results) = mpsc::channel();
    let _raw = RawTerminal::start()?;
    let mut out = io::stdout();
    picker.draw(&mut out)?;
    loop {
        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                // Windows also reports key releases.
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    if let Step::Finish(chosen) = picker.on_key(key) {
                        return Ok(chosen);
                    }
                }
                Event::Resize(..) => {}
                _ => continue,
            }
        } else if let Ok((version, found)) = results.try_recv() {
            picker.on_result(version, found);
        } else {
            if picker.search_at.is_some_and(|at| Instant::now() >= at) {
                picker.search_at = None;
                if let Source::Online(search) = picker.source {
                    let (sender, query) = (sender.clone(), picker.query.clone());
                    let (version, limit) = (picker.version, picker.limit);
                    std::thread::spawn(move || sender.send((version, search(&query, limit))));
                }
            }
            continue;
        }
        picker.draw(&mut out)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct Item(&'static str, Vec<String>);

    impl Named for Item {
        fn name(&self) -> &str {
            self.0
        }
        fn aliases(&self) -> &[String] {
            &self.1
        }
    }

    fn items() -> Vec<Item> {
        let item = |name| Item(name, vec![]);
        let minecraft = Item("Minecraft", vec!["MC".into()]);
        let mut items = vec![item("Minecraft Dungeons"), minecraft, item("Pokémon Legends: Arceus")];
        items.extend([item("Baldur's Gate III"), item("Forza")]);
        items
    }

    #[test]
    fn search_ranks_matches_and_forgives_typos_accents_and_punctuation() {
        let items = items();
        let names = |query| searcher(&items)(query, 8).iter().map(|item| item.0).collect::<Vec<_>>();
        assert_eq!(names("mine"), ["Minecraft", "Minecraft Dungeons"]);
        assert_eq!(names("minecarft")[0], "Minecraft");
        assert_eq!(names("mc")[0], "Minecraft");
        assert_eq!(names("pokemon arceus")[0], "Pokémon Legends: Arceus");
        assert_eq!(names("baldurs gate")[0], "Baldur's Gate III");
        assert!(names("qqqq").is_empty());
        assert!(names("'").is_empty());
    }

    #[test]
    fn find_prefers_the_exact_name_and_accepts_aliases() {
        let items = items();
        assert_eq!(find(&items, "minecraft").unwrap().0, "Minecraft");
        assert_eq!(find(&items, "mc").unwrap().0, "Minecraft");
        assert!(find(&items, "mine").is_none());
    }

    /// Letters are typed; < is Backspace, ^ and v are the arrows, ! is Enter.
    fn press(picker: &mut Picker<Item>, keys: &str) -> Option<Option<&'static str>> {
        for key in keys.chars() {
            let code = match key {
                '<' => KeyCode::Backspace,
                '^' => KeyCode::Up,
                'v' => KeyCode::Down,
                '!' => KeyCode::Enter,
                c => KeyCode::Char(c),
            };
            if let Step::Finish(chosen) = picker.on_key(code.into()) {
                return Some(chosen.map(|item| item.0));
            }
        }
        None
    }

    #[test]
    fn keys_type_move_delete_choose_and_cancel() {
        let items = items();
        let instant = || {
            let search = searcher(&items);
            let source = Source::Instant(Box::new(move |q: &str, n| search(q, n).into_iter().cloned().collect()));
            Picker::new("Which? ", vec![items[4].clone()], source, 8)
        };
        assert_eq!(press(&mut instant(), "!"), Some(Some("Forza"))); // popular list before typing
        assert_eq!(press(&mut instant(), "mine!"), Some(Some("Minecraft")));
        assert_eq!(press(&mut instant(), "minev!"), Some(Some("Minecraft Dungeons")));
        assert_eq!(press(&mut instant(), "minevvv^!"), Some(Some("Minecraft")));
        assert_eq!(press(&mut instant(), "minq<!"), Some(Some("Minecraft")));
        assert_eq!(press(&mut instant(), "qqqq!"), None); // Enter with no matches does nothing
        let cancel = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(matches!(instant().on_key(cancel), Step::Finish(None)));
        let mut typed = instant();
        typed.on_key(KeyEvent::new(
            KeyCode::Char('@'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        ));
        assert_eq!(typed.query, "@");
    }

    #[test]
    fn online_search_blocks_enter_drops_outdated_results_and_shows_failures() {
        let mut picker = Picker::new("Which? ", vec![], Source::Online(|_, _| Ok(vec![])), 8);
        let found = |name| Ok(vec![Item(name, vec![])]);
        press(&mut picker, "ab");
        picker.on_result(1, found("outdated"));
        assert!(picker.matches.is_empty());
        picker.on_result(2, found("right"));
        assert_eq!(picker.matches[0].0, "right");
        assert_eq!(press(&mut picker, "c!"), None); // "right" belongs to "ab"
        assert_eq!(picker.status, "Searching...");
        picker.on_result(3, Err("offline".into()));
        assert_eq!(picker.status, "offline");
        press(&mut picker, "<");
        picker.on_result(4, found("right again"));
        assert_eq!(press(&mut picker, "!"), Some(Some("right again")));
    }
}
