import assert from 'node:assert/strict';
import { test } from 'node:test';
import { coding, pickIcon, splitPath } from './code.mjs';

test('splitPath takes the file and the folder it is in, with either slash', () => {
  assert.deepEqual(splitPath('my-project/src/app.js'), { file: 'app.js', folder: 'src' });
  assert.deepEqual(splitPath('my-project\\app.js'), { file: 'app.js', folder: 'my-project' });
  assert.deepEqual(splitPath('app.js'), { file: 'app.js', folder: undefined });
  assert.deepEqual(splitPath('/'), { file: undefined, folder: undefined });
});

test('pickIcon uses the first matching pattern, or the text icon', () => {
  const table = { '/^package\\.json$/i': { image: 'npm' }, '/\\.json$/i': { image: 'json' } };
  assert.equal(pickIcon(table, 'Package.json'), 'npm');
  assert.equal(pickIcon(table, 'data.json'), 'json');
  assert.equal(pickIcon(table, 'README.md'), 'markdown');
  assert.equal(pickIcon(table, 'notes'), 'text');
});

test('coding avoids the real extension name, and leaves the folder out when there is none', () => {
  assert.equal(coding({ file: 'app.js' }, 'js').name, 'VS Code');
  assert.equal(coding({ file: 'app.js', folder: 'web' }, 'js').state, 'In web');
  assert.equal(coding({ file: 'app.js' }, 'js').state, undefined);
});
