// Needs a server: RAYKIT_API_KEY=test-key raykit-api
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { RayKit, RayKitError } from '../src/index.ts';

const client = new RayKit({ apiKey: process.env.RAYKIT_API_KEY ?? '' });

void test('lists scenes, renders and reports the version', async () => {
  const scenes = await client.scenes();
  assert.ok(scenes.includes('sphere'));
  const jpeg = await client.render({ scene: 'sphere', width: 24, height: 12 });
  assert.deepEqual([...jpeg.slice(0, 3)], [255, 216, 255]);
  assert.match((await client.version()).api, /^1\./);
});

void test('reports API errors', async () => {
  await assert.rejects(client.render({ scene: 'missing' }), (error) => {
    assert.ok(error instanceof RayKitError);
    return error.code === 'invalid_request' && error.status === 422;
  });
  await assert.rejects(new RayKit({ apiKey: 'wrong' }).scenes(), (error) => {
    assert.ok(error instanceof RayKitError);
    return error.code === 'unauthorized' && error.status === 401;
  });
});
