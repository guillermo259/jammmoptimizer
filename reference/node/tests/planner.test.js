import test from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { parseSizes, buildImagePlan } from '../src/core/planner.js';
import { runWithConcurrency } from '../src/core/scheduler.js';

test('normaliza escalas y anchos, conserva el orden y descarta duplicados', () => {
  assert.equal(parseSizes(null), null);
  assert.equal(parseSizes('   '), null);
  assert.deepEqual(parseSizes('0.5x, 1X,1.00x,2x,3x,480,0480w,800w,1200').map(t => t.suffix),
    ['@0.5x', '@1x', '@2x', '@3x', '-480w', '-800w', '-1200w']);
  for (const input of ['0x','0','1,,2','1x,','-2x','3.5w','NaN','abc','1e2']) {
    assert.throws(() => parseSizes(input), /sizes/);
  }
});

test('planifica las escalas respecto del ancho base y respeta anchos fijos', () => {
  const options = { output: 'out', keepOriginals: true, format: 'jpeg', width: 240, sizes: '0.001x,1x,2x,480,800,1200' };
  const plan = buildImagePlan({ relativePath: 'galeria/paisaje.v2.png', sourceWidth: 900, options });
  assert.equal(plan.originalDest, path.join('out','originals','galeria','paisaje.v2.png'));
  assert.deepEqual(plan.variants.map(v => v.targetWidth), [1,240,480,480,800,1200]);
  assert.equal(plan.variants[2].dest, path.join('out','optimized','galeria','paisaje.v2@2x.jpg'));
  const single = buildImagePlan({ relativePath: 'a.JPG', sourceWidth: 400, options: { output:'out', format:'webp' } });
  assert.equal(single.originalDest, null);
  assert.deepEqual(single.variants, [{ dest: path.join('out','optimized','a.webp'), targetWidth:null, suffix:'' }]);
});

test('la cola reutiliza el trabajador libre y aísla los errores', async () => {
  const events = [];
  let release;
  const first = new Promise(resolve => { release = resolve; });
  const results = await runWithConcurrency([0,1,2], 2, async n => {
    events.push(n);
    if (n === 0) await first;
    if (n === 1) throw new Error('error individual');
    if (n === 2) release();
    events.push('fin' + n);
    return n;
  });
  assert.deepEqual(events, [0,1,2,'fin2','fin0']);
  assert.equal(results[2].value, 2);
  assert.match(results[1].error.message, /individual/);
});
