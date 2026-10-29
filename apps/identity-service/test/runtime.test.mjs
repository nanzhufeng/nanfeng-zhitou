import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { resolvePrivateRoot, serviceRoot } from '../src/runtime.mjs';

test('bundled service uses only an explicit absolute private data root', () => {
  const isolated = resolve(tmpdir(), 'nanfeng-identity-runtime-fixture');
  assert.equal(resolvePrivateRoot({ NANFENG_IDENTITY_SERVICE_ROOT: isolated }), isolated);
  assert.throws(() => resolvePrivateRoot({ NANFENG_IDENTITY_SERVICE_ROOT: 'relative-root' }), /absolute/i);
  assert.throws(() => resolvePrivateRoot({ NANFENG_IDENTITY_SERVICE_ROOT: '' }), /absolute/i);
  assert.equal(resolvePrivateRoot({}), serviceRoot, 'repository development retains its prior root');
});
