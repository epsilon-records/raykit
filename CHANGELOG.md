# Release notes

## 24 December 2026

### Added

- The gallery and 404 page are available in Dutch at [/nl/](https://raykit.co/nl/) and German at [/de/](https://raykit.co/de/), with a language selector in the footer. The Dutch and German copy is machine-written and has not been reviewed by a native speaker. The license text stays in English.
- The local HTTP API has a version in its path: `GET /v1/scenes`, `POST /v1/render` and `GET /v1/version`. The [versioning policy](https://github.com/epsilon-records/raykit/blob/master/docs/api-versioning.md) explains what can change.
- `raykit-api` serves an API reference at `/docs` on your own machine, where you can send requests from the browser.
- Set `RAYKIT_API_KEY` to make the local API require a key. Without it, the API stays open to your machine only, as before.
- A [TypeScript SDK](https://github.com/epsilon-records/raykit/tree/master/sdk/typescript) covers the whole `/v1` API.
- [humans.txt](https://raykit.co/humans.txt) credits the people and tools behind the site.

### Changed

- Gallery previews load as smaller AVIF images, with JPEG as the fallback.
- A site deploy now fails if its homepage scores below 100 in any of four Lighthouse categories: performance, accessibility, best practices and SEO.
- The code has one automated format, and every pull request is linted.

### Deprecated

- The original `/scenes` and `/render` API paths still work until 24 December 2027. Use the `/v1` paths instead.

### Not available yet

- Language account sync is not active. Your language choice is saved in your browser only.
- There is no hosted RayKit API. You run `raykit-api` yourself.
- The TypeScript SDK is not published to npm. Build it from a checkout of the repository.
