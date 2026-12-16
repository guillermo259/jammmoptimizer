#!/usr/bin/env node
import { main } from '../src/index.js';

try {
  process.exitCode = await main();
} catch (error) {
  console.error('JammmOptimizer · ' + error.message);
  process.exitCode = 1;
}
