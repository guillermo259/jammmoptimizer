#!/usr/bin/env node
// Compatibilidad con npm start y npm link. El motor se ejecuta en Rust.
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const binary = process.platform === 'win32' ? 'jammmoptimizer.exe' : 'jammmoptimizer';
const path = fileURLToPath(new URL('../target/release/' + binary, import.meta.url));
const child = spawn(path, process.argv.slice(2), { stdio: 'inherit' });
child.on('error', error => {
  console.error(error.code === 'ENOENT' ? 'Primero ejecuta cargo build --release --locked' : error.message);
  process.exitCode = 1;
});
child.on('exit', code => { process.exitCode = code ?? 1; });
