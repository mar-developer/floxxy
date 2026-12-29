import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

// Copy just the two expected installers. Never publish the containing folder.
const files = { Mac: 'Floxxy-ad-hoc.dmg', Windows: 'Floxxy-Setup-x64.exe' };

export function localDownloads(folder, site) {
  const dest = join(site, 'download');
  if (!folder) {
    // A release or preview build must not leave old installers exposed.
    for (const name of [...Object.values(files), 'SHA256SUMS']) rmSync(join(dest, name), { force: true });
    return null;
  }
  if (resolve(folder) === resolve(dest)) throw Error('Use a separate installer folder');
  const installers = Object.entries(files).map(([system, file]) => {
    const data = readFileSync(join(folder, file));
    if (!data.length) throw Error('Empty installer for ' + system);
    const sha256 = createHash('sha256').update(data).digest('hex');
    return { system, file, data, sha256 };
  });
  mkdirSync(dest, { recursive: true });
  const links = {};
  for (const { system, file, data, sha256 } of installers) {
    writeFileSync(join(dest, file), data);
    links[system] = { released: true, local: true, file, bytes: data.length, sha256 };
  }
  writeFileSync(join(dest, 'SHA256SUMS'), installers.map(i => i.sha256 + '  ' + i.file + '\n').join(''));
  return links;
}
