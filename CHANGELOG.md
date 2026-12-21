# Changelog

## [0.3.0](https://github.com/turbopuffer/turbopuffer-rust/compare/v0.2.0...v0.3.0) (2026-12-21)


### Features

* docs: add an error responses page ([667fe76](https://github.com/turbopuffer/turbopuffer-rust/commit/667fe76a4dcc6f1daafa1d11594c8613b1aa2128))
* spec: add order_by as an alias of rank_by ([493397d](https://github.com/turbopuffer/turbopuffer-rust/commit/493397d98564c1f362f280054520874ae69deeb6))
* tpuf-engine: report percentage progress in `copy_from_namespace` ([b441ab2](https://github.com/turbopuffer/turbopuffer-rust/commit/b441ab2126c66e5bc7006cd59abb44049328bafd))

## [0.2.0](https://github.com/turbopuffer/turbopuffer-rust/compare/v0.1.0...v0.2.0) (2026-12-15)


### Features

* add a decoder for base64 query vectors ([#28](https://github.com/turbopuffer/turbopuffer-rust/issues/28)) ([00852de](https://github.com/turbopuffer/turbopuffer-rust/commit/00852de92853ea67fcb3f17de7418388f38212d7))
* Docs: Distinct and CountDistinct aggregate functions. ([5a011fe](https://github.com/turbopuffer/turbopuffer-rust/commit/5a011fe0ea36f36b7217b992561a6f6a8f8cd1ba))
* docs: document expressions in aggregate_by and group_by ([8546bde](https://github.com/turbopuffer/turbopuffer-rust/commit/8546bded422c58ca1f1d8338247171296530876a))
* spec: fill in and fix OpenAPI descriptions, and lint for missing ones ([6243300](https://github.com/turbopuffer/turbopuffer-rust/commit/62433002f4ee583bbdbb3c9c77a06b9549537dc3))


### Bug Fixes

* send the gzipped body when tracing connections ([7824d26](https://github.com/turbopuffer/turbopuffer-rust/commit/7824d26710d909ad378fab191cbf118ffef4e512))

## [0.1.0](https://github.com/turbopuffer/turbopuffer-rust/compare/v0.1.0-beta.2...v0.1.0) (2026-12-14)


### Features

* docs: document avg, min, and max aggregates ([1634611](https://github.com/turbopuffer/turbopuffer-rust/commit/1634611ef76b7123956030480f3aca07e76942f7))
* docs: document the ApproxPercentile aggregate ([04248a1](https://github.com/turbopuffer/turbopuffer-rust/commit/04248a123ede95dfea0e809b818bf8bbfb2d4b8a))
* openapi: add encryption_context to customer-managed encryption ([4cd974b](https://github.com/turbopuffer/turbopuffer-rust/commit/4cd974b38a5f8af2ca61c3b378edbaceb534af19))
* spec: add last_write_at, defaults, and the delete 404 ([8b70dc9](https://github.com/turbopuffer/turbopuffer-rust/commit/8b70dc97d652474493a032aee776a6f4aaa50096))
* spec: split query consistency into strong and eventual variants ([1234b31](https://github.com/turbopuffer/turbopuffer-rust/commit/1234b317b3deaa04748a17f5c834735cc49cbda5))
* tpuf-engine: add max_staleness_seconds to eventual consistency ([0b99096](https://github.com/turbopuffer/turbopuffer-rust/commit/0b990968cdd252ea119c55e513219c87f4d39ab1))


### Bug Fixes

* preserve request headers during async polling ([#25](https://github.com/turbopuffer/turbopuffer-rust/issues/25)) ([c91ed46](https://github.com/turbopuffer/turbopuffer-rust/commit/c91ed4658a3d358e759beec48cf1bc55ad90bcce))


### Chores

* graduate from beta to stable releases ([#26](https://github.com/turbopuffer/turbopuffer-rust/issues/26)) ([c66dda0](https://github.com/turbopuffer/turbopuffer-rust/commit/c66dda0dc6d5611a7a8fc1aee20d081773b1a974))

## [0.1.0-beta.2](https://github.com/turbopuffer/turbopuffer-rust/compare/v0.1.0-beta.1...v0.1.0-beta.2) (2026-10-27)


### Bug Fixes

* Stop polling an operation once the request's timeout runs out ([#23](https://github.com/turbopuffer/turbopuffer-rust/issues/23)) ([eaaa04d](https://github.com/turbopuffer/turbopuffer-rust/commit/eaaa04da5d3b7f3f93ca95256bdbe82dcc6422c3))


### Chores

* Encode vectors in a `before_send` hook instead of generated code ([#21](https://github.com/turbopuffer/turbopuffer-rust/issues/21)) ([b6f541f](https://github.com/turbopuffer/turbopuffer-rust/commit/b6f541f0f0e8568001b05cc0db291bf193e6fc42))

## [0.1.0-beta.1](https://github.com/turbopuffer/turbopuffer-rust/compare/v0.1.0-alpha.2...v0.1.0-beta.1) (2026-10-23)


### Chores

* Release 0.1.0-beta.1 ([#19](https://github.com/turbopuffer/turbopuffer-rust/issues/19)) ([e66cefd](https://github.com/turbopuffer/turbopuffer-rust/commit/e66cefdecdb1dcc35ae596b92634eb77075ccc03))

## [0.1.0-alpha.2](https://github.com/turbopuffer/turbopuffer-rust/compare/v0.1.0-alpha.1...v0.1.0-alpha.2) (2026-10-22)


### Features

* Base64-encode upserted vectors on writes ([#13](https://github.com/turbopuffer/turbopuffer-rust/issues/13)) ([452a123](https://github.com/turbopuffer/turbopuffer-rust/commit/452a1236074015d4a7d17a46fb4580d927bbe971))


### Bug Fixes

* Decode v1 encryption in `update_metadata()` responses ([#14](https://github.com/turbopuffer/turbopuffer-rust/issues/14)) ([c90072a](https://github.com/turbopuffer/turbopuffer-rust/commit/c90072a9dee1a8d5304884c1475f47e70bfa9624))


### Chores

* Declare `respond_async` above the imports in `transport.rs` ([#18](https://github.com/turbopuffer/turbopuffer-rust/issues/18)) ([06f9cbc](https://github.com/turbopuffer/turbopuffer-rust/commit/06f9cbc13deeb76e4d9fe1099f1b2d228660cad8))
* Keep releases on the prerelease line ([#16](https://github.com/turbopuffer/turbopuffer-rust/issues/16)) ([86ca139](https://github.com/turbopuffer/turbopuffer-rust/commit/86ca1398f38d988945b086ed7a8c530ee4b19955))
* Move custom code out of the way of generated changes ([#17](https://github.com/turbopuffer/turbopuffer-rust/issues/17)) ([9a2453b](https://github.com/turbopuffer/turbopuffer-rust/commit/9a2453b7b91e763500ef23f57ae5458399678631))

## [0.1.0-alpha.1](https://github.com/turbopuffer/turbopuffer-rust/compare/v0.0.1...v0.1.0-alpha.1) (2026-10-21)


### Features

* Bound document IDs to 0 so they become `u64` in Rust ([16d8a28](https://github.com/turbopuffer/turbopuffer-rust/commit/16d8a289824944e78d191e91061d5b8b43ce902f))
* OpenAPI: Add missing descriptions to prettify docblocks in output SDKs ([b9c4d9c](https://github.com/turbopuffer/turbopuffer-rust/commit/b9c4d9c0aeb15530d5e3a3b4ca43e820db0e52e2))
* OpenAPI: More unsigned ints for Rust to make `u64` ([cade8ff](https://github.com/turbopuffer/turbopuffer-rust/commit/cade8ff8fc4d554f2d3ba59418ad75131201987f))
* Send client-generated request IDs ([#10](https://github.com/turbopuffer/turbopuffer-rust/issues/10)) ([12da071](https://github.com/turbopuffer/turbopuffer-rust/commit/12da07157a708e87987d060289d3aefd74c60839))


### Chores

* regenerate SDK ([613d6a4](https://github.com/turbopuffer/turbopuffer-rust/commit/613d6a4b01c596986b0cddf68d7a51b465f5438d))
* release 0.1.0-alpha.1 ([#11](https://github.com/turbopuffer/turbopuffer-rust/issues/11)) ([31eb0f9](https://github.com/turbopuffer/turbopuffer-rust/commit/31eb0f99bf9eab151d07e4e02793fcaa01423a5c))
