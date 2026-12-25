# API versioning

RayKit's HTTP API puts the major version in the path. The current version is `/v1`.

| Path | Purpose |
|---|---|
| `GET /v1/scenes` | List scene IDs |
| `POST /v1/render` | Render a JPEG |
| `GET /v1/version` | Report the API version, major version and Python package version |
| `GET /docs` | API reference where you can send requests |
| `GET /openapi.json` | Contract for the current major version. Discovery and any future health or well-known paths stay unversioned |

`info.version` in the contract holds the full version, such as `1.1.0`. Every `/v1` response repeats it in `X-API-Version`, errors included. It is separate from the package version.

## What can change

Additive changes stay in `/v1` and raise the minor version: new endpoints, optional request fields, response fields, headers, scene IDs and error codes. Clients must ignore response fields they do not know and treat an unknown error code by its HTTP status.

Breaking changes need `/v2`: removing or renaming a path or field, changing a type or default, adding a required field, tightening a limit, or changing what an existing error code means. `/v1` then keeps working for at least 12 months.

Rendered pixels and JPEG bytes may change when the renderer is fixed or improved. They are not part of the contract.

## Deprecation

A deprecated path keeps its behavior until its sunset date and adds these headers:

- `Deprecation`, the date it was deprecated ([RFC 9745](https://www.rfc-editor.org/rfc/rfc9745))
- `Sunset`, the earliest date it can be removed ([RFC 8594](https://www.rfc-editor.org/rfc/rfc8594))
- `Link`, with the replacement as `successor-version` and this page as `deprecation`

The original `/scenes` and `/render` paths were deprecated on 24 December 2026 and end on 24 December 2027. They are aliases of the `/v1` paths rather than 308 redirects, so clients that do not follow redirects keep working.

## Clients and webhooks

Each SDK release targets one major version. The Rust and Python SDKs run the renderer locally and do not call HTTP. The API sends no webhooks. If it ever does, each payload and its headers will carry the API version.
