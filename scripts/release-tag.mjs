import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const run = (cmd, ...args) => execFileSync(cmd, args, { encoding: 'utf8' }).trim();
const metadata = JSON.parse(run('cargo', 'metadata', '--locked', '--no-deps', '--format-version', '1'));
const { version } = metadata.packages.find((pkg) => pkg.name === 'diw');
const tag = `v${version}`;

function fail(message) {
  console.error(message);
  process.exit(1);
}

const action = process.argv[2];
if (action === 'check') {
  if (process.env.GITHUB_REF_NAME !== tag) {
    fail(`Expected tag ${tag} from Cargo.toml, got ${process.env.GITHUB_REF_NAME ?? 'no tag'}.`);
  }
} else if (action !== 'create') {
  fail('Use check to verify a CI tag or create to tag the current commit locally.');
}

const headings = readFileSync('CHANGELOG.md', 'utf8').split(/\r?\n/);
if (!headings.includes(`## ${version}`)) {
  fail(`Add a "## ${version}" section to CHANGELOG.md before tagging.`);
}

if (action === 'create') {
  if (run('git', 'status', '--porcelain')) fail('Commit or set aside local changes before tagging.');
  run('git', 'tag', '--annotate', tag, '--message', `diw ${version}`);
  console.log(`Created local tag ${tag}.`);
} else {
  console.log(`${tag} matches Cargo.toml and CHANGELOG.md.`);
}
