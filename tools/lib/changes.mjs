// What a changed file can touch: shared by the tools that run only what a change can break.

import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';

/** A Rust file that is compiled into tests only: it changes no play. */
export const testOnly = (file) => /^crates\/([^/]+\/src\/(.*\/)?(spec|tests|testing)(\.rs$|\/)|blip\/src\/play\.rs$)/.test(file);

/** The blip-spec release a `crates/blip/src/spec.rs` names. */
export const specVersion = (text) => /VERSION: &str = "([^"]+)"/.exec(text)?.[1];

/** A release of blip-spec, where the Rust tests keep it, fetched if it is not there yet. */
function release(root, version) {
  const dir = path.join(root, 'target/blip-spec', version);
  if (!existsSync(dir)) {
    execFileSync('git', ['-c', 'advice.detachedHead=false', 'clone', '--quiet', '--depth', '1', '--branch', version,
      'https://github.com/jacobandresen/blip-spec', dir], { stdio: 'ignore' });
  }
  return dir;
}

/** The games whose spec, or a shared file it names, differs between two directories of specs. */
export function changedSpecs(before, after) {
  const files = (dir) => new Map(['', 'shared'].flatMap((sub) => {
    const at = path.join(dir, sub);
    return existsSync(at) ? readdirSync(at).filter((f) => f.endsWith('.spec')).map((f) => [path.posix.join(sub, f), readFileSync(path.join(at, f), 'utf8')]) : [];
  }));
  const was = files(before), now = files(after);
  const same = (file) => was.get(file) === now.get(file);
  return [...now].filter(([file]) => !file.startsWith('shared/')).filter(([file, text]) => !same(file)
    || [...text.matchAll(/^shares ([^#\n]+)/gm)].some(([, name]) => !same(`shared/${name.trim().replaceAll(' ', '-')}.spec`)))
    .map(([file]) => path.basename(file, '.spec'));
}

/** The games whose spec changed between two releases. */
export const changedBetween = (root, from, to) => changedSpecs(release(root, from), release(root, to));
