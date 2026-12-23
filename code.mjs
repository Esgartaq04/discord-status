// File type table and icons from the VSCord extension (MIT), pinned to one version.
const VSCORD = 'https://raw.githubusercontent.com/leonardssh/vscord/1807e6d0e0c63adf4019d9a4d654cd3742ab559b';
const icon = (name) => `${VSCORD}/assets/icons/${name}.png`;

// "my-project/src/app.js" is the file app.js in the folder src.
export function splitPath(path) {
  const parts = path.split(/[\\/]+/).filter(Boolean);
  return { file: parts.pop(), folder: parts.pop() };
}

// Types missing from the table, because the extension gets them from VS Code itself.
const EXTRA = { md: 'markdown', html: 'html', htm: 'html', cjs: 'js', ipynb: 'python', h: 'c', ini: 'manifest' };

// The table maps patterns written as "/pattern/flags" to an icon name; the first match wins.
export function pickIcon(table, file) {
  const match = Object.entries(table).find(([key]) => {
    const [, pattern, flags] = key.match(/^\/(.*)\/(\w*)$/s) ?? [];
    return pattern && new RegExp(pattern, flags).test(file);
  });
  return match?.[1].image ?? EXTRA[file.split('.').pop().toLowerCase()] ?? 'text';
}

export async function findIcon(file) {
  try {
    const res = await fetch(`${VSCORD}/src/data/languages.json`, { signal: AbortSignal.timeout(5000) });
    return pickIcon((await res.json()).KNOWN_EXTENSIONS, file);
  } catch {
    return 'text'; // a missing icon should not stop the status
  }
}

// "Watching" because a real game covers "Playing", and "VS Code" because a real extension's
// "Visual Studio Code" status would clash with the same name.
export const coding = ({ file, folder }, iconName) => ({
  type: 3,
  name: 'VS Code',
  details: `Working on ${file}`,
  state: folder && `In ${folder}`,
  assets: { large_image: icon(iconName), small_image: icon('vscode'), small_text: 'Visual Studio Code' },
});
