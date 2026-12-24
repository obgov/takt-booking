import { execFileSync } from 'node:child_process';
import path from 'node:path';

import { existsSync, mkdirSync, readFileSync } from 'node:fs';

const lock = readFileSync('Cargo.lock', 'utf8');
const version = lock.match(/^name = "laravel-rust"\r?\nversion = "([0-9.]+)"/m)?.[1];
if (!version) throw new Error('No locked laravel-rust release found');
const cached = path.resolve('target', 'framework-docs', version);
const ready = () => ['documentation.md', 'tasks.md', 'http-client.md'].every(name => existsSync(path.join(cached, name)));
if (ready()) {
    console.log(cached);
    process.exit(0);
}

let rustc;
try {
    rustc = execFileSync('rustc', ['-vV'], { encoding: 'utf8' });
} catch (error) {
    if (error.code !== 'ENOENT') throw error;
    const source = execFileSync('docker', [
        'exec', 'takt-build', 'find', '/usr/local/cargo/registry/src',
        '-type', 'd', '-path', '*/laravel-rust-' + version + '/docs', '-print', '-quit',
    ], { encoding: 'utf8' }).trim();
    if (!source) throw new Error('Fetch the locked dependencies in takt-build first');
    mkdirSync(cached, { recursive: true });
    execFileSync('docker', ['cp', 'takt-build:' + source + '/.', cached]);
    if (!ready()) throw new Error('Incomplete Laravel Rust documentation');
    console.log(cached);
    process.exit(0);
}
const host = rustc.match(/^host:\s*(\S+)/m)?.[1];

if (!host) {
    console.error('could not determine rustc host target');
    process.exit(1);
}

const args = ['metadata', '--locked', '--format-version', '1', '--filter-platform', host];
const execOptions = { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 };

let raw;

try {
    raw = execFileSync('cargo', [...args, '--offline'], {
        ...execOptions,
        stdio: ['ignore', 'pipe', 'ignore'],
    });
} catch {
    try {
        raw = execFileSync('cargo', args, execOptions);
    } catch (error) {
        process.exit(error.status ?? 1);
    }
}

const meta = JSON.parse(raw);
const workspaceMembers = new Set(meta.workspace_members ?? []);
const pkg = meta.packages.find((entry) => entry.name === 'laravel-rust' && !workspaceMembers.has(entry.id));

if (!pkg) {
    console.error('laravel-rust package not found in cargo metadata');
    process.exit(1);
}

console.log(path.join(path.dirname(pkg.manifest_path), 'docs'));
