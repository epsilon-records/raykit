# RayKit TypeScript SDK

A client for version 1 of the [RayKit HTTP API](../../README.md#rest-and-mcp). It has no runtime dependencies and needs Node 22.18 or later. The package is not published to npm.

From the repository root, build it and add it to your project:

```sh
npm ci
npm run build --workspace sdk/typescript
cd /path/to/your/project
npm install /path/to/raykit/sdk/typescript
```

Start `raykit-api`, then:

```ts
import { writeFile } from 'node:fs/promises';
import { RayKit, RayKitError } from '@epsilon-records/raykit';

const raykit = new RayKit();

try {
  console.log(await raykit.scenes());
  await writeFile('sphere.jpg', await raykit.render({ scene: 'sphere', width: 160, height: 90 }));
} catch (error) {
  if (error instanceof RayKitError) console.error(error.code, error.status);
  else throw error;
}
```

| Method                             | Endpoint          | Result                          |
| ---------------------------------- | ----------------- | ------------------------------- |
| `scenes()`                         | `GET /v1/scenes`  | Every scene ID                  |
| `render({ scene, width, height })` | `POST /v1/render` | JPEG bytes as a `Uint8Array`    |
| `version()`                        | `GET /v1/version` | API, major and package versions |

Each method also accepts `{ signal }` to cancel the request.

## Options

| Option       | Default                 | Purpose                                                                          |
| ------------ | ----------------------- | -------------------------------------------------------------------------------- |
| `baseUrl`    | `http://127.0.0.1:8000` | Server origin                                                                    |
| `apiKey`     | none                    | Sent as `Authorization: Bearer`. Needed only if the server sets `RAYKIT_API_KEY` |
| `timeoutMs`  | 35000                   | Limit for each attempt. The server stops a render after 30 seconds               |
| `maxRetries` | 2                       | Extra attempts after `busy`, HTTP 429 or a failed connection                     |
| `fetch`      | global `fetch`          | Replacement for tests or proxies                                                 |

The server accepts one render at a time and answers `busy` to others. The client waits 250 ms before the first retry and doubles that each time, or follows `Retry-After`.

## Errors

Every failure is a `RayKitError` with a `code`, and a `status` if the server answered.

- From the API: `invalid_request`, `unauthorized`, `busy`, `renderer_unavailable`, `timeout`
- From the client: `connection_failed`, `client_timeout`, `aborted`, `unexpected_response`, and `invalid_request` without a `status` if the request cannot be written as JSON

A later 1.x server may add codes, so handle unknown ones by `status`.

## What the API does not have

- Pagination: `scenes()` returns the full list.
- Idempotency keys: no endpoint changes anything, so retries are safe.
- Webhooks: the API sends none.

The client calls `/v1` only. See the [versioning policy](../../docs/api-versioning.md).
