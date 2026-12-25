// Unit tests with a replaced fetch. They need no server.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { inspect } from 'node:util';

import { RayKit, RayKitError, type RayKitOptions } from '../src/index.ts';

// What the replaced fetch does: answer, or fail as a broken connection would.
type Reply = Response | Error;

// Make a client that receives these replies in order, and record what it sends.
function setup(replies: Reply[], options: RayKitOptions = {}) {
  const calls: { url: string; init: RequestInit }[] = [];
  const client = new RayKit({
    ...options,
    fetch: (input, init) => {
      calls.push({ url: input as string, init: init ?? {} });
      const reply = replies.shift();
      assert.ok(reply, 'unexpected request');
      return reply instanceof Error ? Promise.reject(reply) : Promise.resolve(reply);
    },
  });
  return { client, calls };
}

const json = (body: unknown, init?: ResponseInit) => Response.json(body, init);
// Check the code and status of a rejection.
const code = (expected: string, status?: number) => (error: unknown) => {
  assert.ok(error instanceof RayKitError);
  assert.equal(error.code, expected);
  assert.equal(error.status, status);
  return true;
};

void test('covers every operation in the contract', async () => {
  const contract = JSON.parse(
    await readFile(new URL('../../../docs/openapi.json', import.meta.url), 'utf8'),
  ) as { info: { version: string }; paths: Record<string, Record<string, unknown>> };
  const { client, calls } = setup([
    json(['sphere']),
    new Response(new Uint8Array([255, 216]), { headers: { 'Content-Type': 'image/jpeg' } }),
    json({ api: contract.info.version, major: 'v1', package: '0.1.0', later: true }),
  ]);
  assert.deepEqual(await client.scenes(), ['sphere']);
  assert.deepEqual([...(await client.render({ scene: 'sphere', width: 24 }))], [255, 216]);
  assert.equal((await client.version()).api, contract.info.version);

  const used = calls.map(({ url, init }) => `${init.method ?? ''} ${new URL(url).pathname}`);
  const offered = Object.entries(contract.paths).flatMap(([path, methods]) =>
    Object.keys(methods).map((method) => `${method.toUpperCase()} ${path}`),
  );
  assert.deepEqual(used.sort(), offered.sort());
  assert.equal(calls[1]?.init.body, '{"scene":"sphere","width":24}');
});

void test('sends the key only in the Authorization header', async () => {
  const { client, calls } = setup([json([]), json({ error: 'unauthorized' }, { status: 401 })], {
    apiKey: 'secret',
    baseUrl: 'http://localhost:9000/',
  });
  await client.scenes();
  assert.equal(calls[0]?.url, 'http://localhost:9000/v1/scenes');
  assert.equal(new Headers(calls[0]?.init.headers).get('authorization'), 'Bearer secret');
  assert.equal(calls[0]?.init.redirect, 'error');
  await assert.rejects(client.scenes(), (error) => {
    assert.ok(!inspect(error).includes('secret'));
    return code('unauthorized', 401)(error);
  });
  assert.ok(!inspect(client, { showHidden: true }).includes('secret'));
});

void test('omits the Authorization header without a key', async () => {
  const { client, calls } = setup([json([])]);
  await client.scenes();
  assert.equal(new Headers(calls[0]?.init.headers).get('authorization'), null);
});

void test('retries a busy server, a rate limit and a failed connection', async () => {
  for (const reply of [
    json({ error: 'busy' }, { status: 503 }),
    new Response('slow down', { status: 429 }),
    new TypeError('fetch failed'),
  ]) {
    const { client, calls } = setup([reply, json(['sphere'])]);
    assert.deepEqual(await client.scenes(), ['sphere']);
    assert.equal(calls.length, 2);
  }
});

void test('waits for a Retry-After date', async () => {
  const date = new Date(Date.now() + 2000).toUTCString();
  const { client } = setup([
    new Response('slow down', { status: 429, headers: { 'Retry-After': date } }),
    json([]),
  ]);
  const start = Date.now();
  await client.scenes();
  assert.ok(Date.now() - start > 700);
});

void test('reports a cancelled error response as aborted', async () => {
  const control = new AbortController();
  const body = new ReadableStream({
    start: (stream) => {
      control.signal.addEventListener('abort', () => {
        stream.error(control.signal.reason);
      });
    },
  });
  const { client } = setup([new Response(body, { status: 503 })]);
  const waiting = client.scenes({ signal: control.signal });
  setTimeout(() => {
    control.abort();
  }, 20);
  await assert.rejects(waiting, code('aborted', 503));
});

void test('repeats the original request', async () => {
  const { client, calls } = setup([
    json({ error: 'busy' }, { status: 503 }),
    new Response('jpeg', { headers: { 'Content-Type': 'image/jpeg' } }),
  ]);
  const request = { scene: 'sphere' };
  const image = client.render(request);
  request.scene = 'teapot';
  await image;
  assert.deepEqual(
    calls.map(({ init }) => init.body),
    ['{"scene":"sphere"}', '{"scene":"sphere"}'],
  );
});

void test('reports a request that JSON cannot hold', async () => {
  const { client, calls } = setup([]);
  const request = { scene: 'sphere', extra: 1n };
  await assert.rejects(client.render(request), code('invalid_request', undefined));
  assert.equal(calls.length, 0);
});

void test('releases a response it rejects', async () => {
  let cancelled = false;
  const body = new ReadableStream({
    cancel: () => {
      cancelled = true;
    },
  });
  await assert.rejects(
    setup([new Response(body)]).client.render({ scene: 'sphere' }),
    code('unexpected_response', 200),
  );
  assert.ok(cancelled);
});

void test('stops after maxRetries', async () => {
  const { client, calls } = setup(
    [json({ error: 'busy' }, { status: 503 }), json({ error: 'busy' }, { status: 503 })],
    { maxRetries: 1 },
  );
  await assert.rejects(client.scenes(), code('busy', 503));
  assert.equal(calls.length, 2);
});

void test('does not retry other errors', async () => {
  for (const [name, status] of [
    ['invalid_request', 422],
    ['renderer_unavailable', 503],
    ['timeout', 504],
    ['added_later', 418],
  ] as const) {
    const { client, calls } = setup([json({ error: name }, { status })]);
    await assert.rejects(client.render({ scene: 'sphere' }), code(name, status));
    assert.equal(calls.length, 1);
  }
});

void test('rejects responses that are not the API', async () => {
  const page = () => new Response('<html>', { headers: { 'Content-Type': 'text/html' } });
  await assert.rejects(setup([page()]).client.scenes(), code('unexpected_response', 200));
  await assert.rejects(
    setup([page()]).client.render({ scene: 'sphere' }),
    code('unexpected_response', 200),
  );
  await assert.rejects(
    setup([json({ api: '2.0.0', major: 'v2', package: '1' })]).client.version(),
    code('unexpected_response', 200),
  );
});

void test('separates a caller abort from a timeout', async () => {
  const hang: typeof fetch = (_input, init) =>
    new Promise((_resolve, reject) => {
      const signal = init?.signal;
      const stop = () => {
        reject(signal?.reason as Error);
      };
      if (signal?.aborted) stop();
      else signal?.addEventListener('abort', stop);
    });
  const slow = new RayKit({ fetch: hang, timeoutMs: 20 });
  // AbortSignal.timeout does not keep Node running on its own.
  const alive = setInterval(() => undefined, 1000);
  try {
    await assert.rejects(slow.scenes(), code('client_timeout'));
    const signal = AbortSignal.abort();
    await assert.rejects(new RayKit({ fetch: hang }).scenes({ signal }), code('aborted'));
    const control = new AbortController();
    const { client } = setup([json({ error: 'busy' }, { status: 503 })]);
    const waiting = client.scenes({ signal: control.signal });
    setTimeout(() => {
      control.abort();
    }, 20);
    await assert.rejects(waiting, code('aborted'));
  } finally {
    clearInterval(alive);
  }
});
