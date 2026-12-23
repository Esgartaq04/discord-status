import readline from 'node:readline';
import { fold } from './covers.mjs';

const plain = (s) => fold(s).replace(/[^\p{L}\p{N} ]/gu, '').trim();

// Higher is better: whole name, start, start of a word, anywhere, all words, then shared letter pairs for typos.
function score(text, q, words, pairs) {
  if (text === q) return 6;
  if (text.startsWith(q)) return 5;
  if (text.includes(` ${q}`)) return 4;
  if (text.includes(q)) return 3;
  if (words.every((w) => text.includes(w))) return 2;
  const similarity = (2 * pairs.filter((p) => text.includes(p)).length) / (pairs.length + text.length - 1);
  return similarity >= 0.4 ? similarity : 0;
}

// Returns a function because the names only need preparing once, not on every key press.
export function gameSearch(games) {
  const index = games.flatMap((game) => [game.name, ...(game.aliases ?? [])].map((n) => ({ game, text: plain(n) })));
  return (query, limit = 8) => {
    const q = plain(query);
    if (!q) return [];
    const words = q.split(/ +/);
    const pairs = Array.from({ length: q.length - 1 }, (_, i) => q.slice(i, i + 2));
    const ranked = index
      .map(({ game, text }) => ({ game, text, score: score(text, q, words, pairs) }))
      .filter((r) => r.score)
      .sort((a, b) => b.score - a.score || a.text.length - b.text.length);
    const byName = new Map();
    for (const { game } of ranked) {
      if (!byName.has(game.name)) byName.set(game.name, game);
      if (byName.size === limit) break;
    }
    return [...byName.values()];
  };
}

// Live search in the terminal. Resolves with the chosen item, or undefined when cancelled.
// search(query, limit, signal) returns items with a name, directly or as a promise.
export async function pick(label, initial, search, input = process.stdin, output = process.stdout) {
  // Leave room for the prompt and the hint, or a short window scrolls the prompt away.
  const limit = Math.min(8, Math.max(1, (output.rows ?? 24) - 2));
  let query = '';
  let selected = 0;
  let matches = initial.slice(0, limit);
  let status = '';
  let pending; // AbortController of the search in progress

  const draw = () => {
    const lines = [
      label + query,
      ...matches.map((m, i) => (i === selected ? `\x1b[36m> ${m.name}\x1b[0m` : `  ${m.name}`)),
      `\x1b[2m${status || 'Up/down to move, Enter to choose, Esc to cancel'}\x1b[0m`,
    ];
    // Clear from the prompt down, print, then put the cursor back after what was typed.
    output.write(`\r\x1b[J${lines.join('\n')}\x1b[${lines.length - 1}A\r\x1b[${label.length + query.length}C`);
  };

  const show = (found, message = 'No matches') => {
    pending = undefined;
    matches = found;
    selected = 0;
    status = found.length || !query.trim() ? '' : message;
  };

  const update = () => {
    pending?.abort();
    if (!query.trim()) return show(initial.slice(0, limit));
    const current = new AbortController();
    const found = search(query, limit, current.signal);
    if (!(found instanceof Promise)) return show(found);
    pending = current;
    status = 'Searching...';
    // Only the latest search may change the screen.
    found.then(
      (items) => current === pending && (show(items), draw()),
      (err) => current === pending && (show([], err.message), draw()),
    );
  };

  readline.emitKeypressEvents(input);
  input.setRawMode(true);
  input.resume();
  output.write('\x1b[?7l'); // no line wrap, so a long name cannot break the redraw
  let onKey;
  try {
    return await new Promise((resolve) => {
      onKey = (str, key) => {
        if (key.name === 'escape' || (key.ctrl && key.name === 'c')) return resolve(undefined);
        if (key.name === 'return' || key.name === 'enter') {
          // While searching, the list still belongs to the previous text.
          if (!pending && matches[selected]) resolve(matches[selected]);
          return;
        }
        if (key.name === 'up') selected = Math.max(selected - 1, 0);
        else if (key.name === 'down') selected = Math.min(selected + 1, Math.max(matches.length - 1, 0));
        else {
          if (key.name === 'backspace') query = [...query].slice(0, -1).join('');
          else if (str && !key.ctrl && !key.meta && str >= ' ') query += str;
          else return;
          update();
        }
        draw();
      };
      input.on('keypress', onKey);
      draw();
    });
  } finally {
    pending?.abort();
    pending = undefined;
    input.off('keypress', onKey);
    input.setRawMode(false);
    input.pause();
    output.write('\r\x1b[J\x1b[?7h');
  }
}
