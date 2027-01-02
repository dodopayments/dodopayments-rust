# Changelog

## [2.0.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.137.0...v2.0.0) (2027-01-02)


### ⚠ BREAKING CHANGES

* **client:** Error::Api has code, headers and body. A response that does not fit its model is Error::Decode, and a webhook that is not valid is Error::Webhook. Error is non-exhaustive
* **client:** an update can clear a field. A nullable field of an update is Option&lt;Option&lt;T&gt;&gt;, and Some(None) sends null
* **client:** a new field or enum value no longer breaks your code. End a request struct with ..Default::default(), and give a match on an enum a _ arm. Response structs, ClientConfig and Environment are non-exhaustive
* **client:** the default timeout is 60 seconds. It was 30
* **webhooks:** UnwrapWebhookEvent and UnsafeUnwrapWebhookEvent are removed. Use WebhookEvent
* **client:** the crate needs Rust 1.85 and uses reqwest 0.13, which it exports. It trusts the certificates of the system, so a minimal container image needs ca-certificates. "Upgrade to 2.0" in the README shows each change with code

### Features

* **api:** list, attach and detach the customers of a discount, with discounts().customers() ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))
* **client:** a new field or enum value no longer breaks your code. End a request struct with ..Default::default(), and give a match on an enum a _ arm. Response structs, ClientConfig and Environment are non-exhaustive ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))
* **client:** an update can clear a field. A nullable field of an update is Option&lt;Option&lt;T&gt;&gt;, and Some(None) sends null ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))
* **client:** ClientConfig::with_http_client takes your own reqwest client, for example with a proxy or one more certificate. The native-tls feature uses the TLS library of the system ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))
* **client:** Error::Api has code, headers and body. A response that does not fit its model is Error::Decode, and a webhook that is not valid is Error::Webhook. Error is non-exhaustive ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))
* **client:** the crate needs Rust 1.85 and uses reqwest 0.13, which it exports. It trusts the certificates of the system, so a minimal container image needs ca-certificates. "Upgrade to 2.0" in the README shows each change with code ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))
* **client:** the default timeout is 60 seconds. It was 30 ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))
* **webhooks:** UnwrapWebhookEvent and UnsafeUnwrapWebhookEvent are removed. Use WebhookEvent ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))


### Bug Fixes

* **docs:** the samples in the README compile, and CI checks them ([7e9d65c](https://github.com/dodopayments/dodopayments-rust/commit/7e9d65c0057271d50e827245f4ab0b4fc1a8bf49))

## [1.137.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.136.2...v1.137.0) (2027-01-02)


### Features

* **client:** idempotency_key() sets the idempotency key of a call ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))
* **client:** if_match() sends the row version on the eight invoice methods that need it ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))
* **webhooks:** client.webhooks().unwrap() verifies a webhook and returns its event. client.webhooks().unsafe_unwrap() reads an event without the check. UnwrapWebhookEvent and UnsafeUnwrapWebhookEvent are deprecated, use WebhookEvent ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))


### Bug Fixes

* **client:** an empty DODO_PAYMENTS_API_KEY counts as not set ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))
* **client:** debug output no longer shows the API key or the password of a base URL, and shows [REDACTED] for secrets, license keys, phone numbers and the headers of a webhook endpoint ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))
* **client:** escape the IDs in a path. If your code escapes IDs itself, remove that. An empty ID, "." and ".." are an error before the request ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))
* **client:** filters take more than one value ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))
* **client:** retry a call when the connection fails while the response body arrives ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))
* **client:** retry the workload identity token exchange after a 429 ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))
* **client:** use a Retry-After header only from 0 to 60 seconds, and the normal back-off otherwise ([6a10b24](https://github.com/dodopayments/dodopayments-rust/commit/6a10b243533480f423264dbd8a6f810ec5e03c2d))

## [1.136.2](https://github.com/dodopayments/dodopayments-rust/compare/v1.136.1...v1.136.2) (2027-01-01)


### Bug Fixes

* **deps:** no longer turn on the tokio features macros and rt-multi-thread. If you use #[tokio::main], turn them on in your own Cargo.toml ([f4087ab](https://github.com/dodopayments/dodopayments-rust/commit/f4087ab024e895d4345e04405f32775b70ee2d5f))


### Documentation

* declare Rust 1.75 as the lowest version, and explain the setup for versions before 1.88 ([f4087ab](https://github.com/dodopayments/dodopayments-rust/commit/f4087ab024e895d4345e04405f32775b70ee2d5f))

## [1.136.1](https://github.com/dodopayments/dodopayments-rust/compare/v1.136.0...v1.136.1) (2027-01-01)


### Bug Fixes

* **client:** send one idempotency key with all attempts of a call that is not a GET ([0884b75](https://github.com/dodopayments/dodopayments-rust/commit/0884b75dd9f90e14530ae8a638bcf1a75b286718))


### Documentation

* name security@dodopayments.com in SECURITY.md ([0884b75](https://github.com/dodopayments/dodopayments-rust/commit/0884b75dd9f90e14530ae8a638bcf1a75b286718))

## [1.136.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.135.0...v1.136.0) (2026-12-31)


### Features

* **api:** trial dates on subscriptions, dispute list filters and network details, Google Pay button style; sync spec to prod 1.129.15 ([551a82b](https://github.com/dodopayments/dodopayments-rust/commit/551a82b2b8821addced81d9c481616401363267c))

## [1.135.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.134.0...v1.135.0) (2026-12-31)


### Features

* **api:** dispute challenge, accept and evidences; stop auto-pagination from skipping the second page ([aaa4f13](https://github.com/dodopayments/dodopayments-rust/commit/aaa4f13b3ce68642cca4b9d222d33df7ebb211e4))
* **api:** object change webhooks, payment cancel, discount reservations and session expire; sync spec to prod 1.128.19 ([ae56d6c](https://github.com/dodopayments/dodopayments-rust/commit/ae56d6c32b672a53e9311198e445d25031743398))
* **api:** object change webhooks, payment cancel, discount reservations and session expire; sync spec to prod 1.128.19 ([0edf519](https://github.com/dodopayments/dodopayments-rust/commit/0edf5191777023cdf6b27090615e6a44b23c2ab3))

## [1.134.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.133.0...v1.134.0) (2026-12-21)


### Features

* **api:** list search, sort and filters, dispute and refund fees; sync spec to prod 1.128.10 ([#128](https://github.com/dodopayments/dodopayments-rust/issues/128)) ([13fe927](https://github.com/dodopayments/dodopayments-rust/commit/13fe927c61ad28c8aeaaac2bc10cd6d7b05a693b))

## [1.133.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.132.0...v1.133.0) (2026-12-18)


### Features

* **api:** credit auto top-up, manual entitlement grants and usage thresholds; sync spec to prod 1.128.8 ([#125](https://github.com/dodopayments/dodopayments-rust/issues/125)) ([ba11794](https://github.com/dodopayments/dodopayments-rust/commit/ba1179438fb97ae7d103064eb351288f23b88c35))

## [1.132.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.131.0...v1.132.0) (2026-12-13)


### Features

* expose GET /me as client.me.retrieve() ([#122](https://github.com/dodopayments/dodopayments-rust/issues/122)) ([563fce9](https://github.com/dodopayments/dodopayments-rust/commit/563fce9604cff4818fcbf84f21ca4d9b8954de68))

## [1.131.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.130.0...v1.131.0) (2026-12-08)


### Features

* **api:** audit logs, catalog translations, brand policies and Ethoca refunds; sync spec to prod 1.127.24 ([40d815d](https://github.com/dodopayments/dodopayments-rust/commit/40d815d782f022c3c0e9082de3f0faf4367378c6))
* **api:** audit logs, catalog translations, brand policies and Ethoca refunds; sync spec to prod 1.127.24 ([9a1a05c](https://github.com/dodopayments/dodopayments-rust/commit/9a1a05c360769806355d0f71deaa4330cdd3449d))

## [1.130.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.129.0...v1.130.0) (2026-12-08)


### Features

* **client:** send an X-Idempotency-Key with each call that is not a GET ([a161c8d](https://github.com/dodopayments/dodopayments-rust/commit/a161c8dddf2a9d8103eeb185c6aa7a8a0830c5ba))
* **client:** send an X-Idempotency-Key with each call that is not a GET ([939552b](https://github.com/dodopayments/dodopayments-rust/commit/939552b95c4cace913e8fb81fdda86d85a49c468))

## [1.129.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.128.0...v1.129.0) (2026-11-16)


### Features

* **api:** trial subscriptions and app installation settings; sync spec to prod 1.124.0 ([8ffc34f](https://github.com/dodopayments/dodopayments-rust/commit/8ffc34fb5599b18b3ec65eac21435251035f33c0))
* **api:** trial subscriptions and app installation settings; sync spec to prod 1.124.0 ([f4993f6](https://github.com/dodopayments/dodopayments-rust/commit/f4993f6e4fafaea09fb762aa7b056e97de394cab))

## [1.128.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.127.0...v1.128.0) (2026-11-10)


### Features

* **api:** billing invoices and upcoming invoice; sync spec to prod 1.122.7 ([#107](https://github.com/dodopayments/dodopayments-rust/issues/107)) ([e86ac43](https://github.com/dodopayments/dodopayments-rust/commit/e86ac43261e2dc5bdd28cb4727f698225fe7c38a))
* **api:** regenerate SDK from latest OpenAPI spec ([#100](https://github.com/dodopayments/dodopayments-rust/issues/100)) ([fff0300](https://github.com/dodopayments/dodopayments-rust/commit/fff030037a8304122be20acc11081f591a2e0fc0))

## [1.127.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.126.0...v1.127.0) (2026-10-28)


### Features

* **api:** regenerate SDK from latest OpenAPI spec ([bfafa8a](https://github.com/dodopayments/dodopayments-rust/commit/bfafa8af223576b7efa90e208d6a2df3e62a9a72))
* **api:** regenerate SDK from latest OpenAPI spec ([b9f49f4](https://github.com/dodopayments/dodopayments-rust/commit/b9f49f41b88fb11731f7067b1717da5cd929037c))

## [1.126.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.125.0...v1.126.0) (2026-10-28)


### Features

* **api:** regenerate SDK from latest OpenAPI spec ([106ded1](https://github.com/dodopayments/dodopayments-rust/commit/106ded1d9a0141745b9353c1f7d4986b314fccad))
* **api:** regenerate SDK from latest OpenAPI spec ([de91bed](https://github.com/dodopayments/dodopayments-rust/commit/de91bed9d3149a99e05c04498b96bcf5dfaa7817))

## [1.125.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.124.1...v1.125.0) (2026-10-28)


### Features

* **api:** workload identity federation ([#92](https://github.com/dodopayments/dodopayments-rust/issues/92)) ([7fcd7bf](https://github.com/dodopayments/dodopayments-rust/commit/7fcd7bf69cef3624e796f8cecaee0ba94515a04b))

## [1.124.1](https://github.com/dodopayments/dodopayments-rust/compare/v1.124.0...v1.124.1) (2026-10-25)


### Chores

* sync generated version strings with the latest release ([#89](https://github.com/dodopayments/dodopayments-rust/issues/89)) ([27451ec](https://github.com/dodopayments/dodopayments-rust/commit/27451ecc9d2213e09c0e6e3c4635f0fa36e32808))

## [1.124.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.123.0...v1.124.0) (2026-10-24)


### Features

* **api:** translations and locales, addon delete/unarchive, meter update, 3DS payment details ([e956e1f](https://github.com/dodopayments/dodopayments-rust/commit/e956e1f597fd5a6a54dc4bf2131f43c21747e76e))
* **api:** translations and locales, addon delete/unarchive, meter update, 3DS payment details ([a4a8966](https://github.com/dodopayments/dodopayments-rust/commit/a4a89665f0d4d6f37d5135ce021b87498216877d))

## [1.123.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.122.0...v1.123.0) (2026-10-21)


### Features

* **api:** payment charge type, usage flag and card details, signed invoice link tokens ([10afada](https://github.com/dodopayments/dodopayments-rust/commit/10afada1f1c105b8b67dbd040f7d0112cb0c0b8a))
* **api:** payment charge type, usage flag and card details, signed invoice link tokens ([d50e46c](https://github.com/dodopayments/dodopayments-rust/commit/d50e46cee73ab3610e1a9faac39ba87b2f275759))

## [1.122.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.121.2...v1.122.0) (2026-10-14)


### Features

* **api:** payment service periods, retry attempts and subscription renewal payment_id ([e77a164](https://github.com/dodopayments/dodopayments-rust/commit/e77a1646791d02beb52782151723410d9ba3b297))
* **api:** payment service periods, retry attempts and subscription renewal payment_id ([ba439ec](https://github.com/dodopayments/dodopayments-rust/commit/ba439ecc5e043ad3afbe84f18f250ecd713e2dfa))

## [1.121.2](https://github.com/dodopayments/dodopayments-rust/compare/v1.121.1...v1.121.2) (2026-10-09)


### Bug Fixes

* **deps:** upgrade SDK toolchains (pnpm, uv, TypeScript 7, Gradle 9, okhttp 5, zod 4) and stop cursor pagination on done ([ca504d5](https://github.com/dodopayments/dodopayments-rust/commit/ca504d5edd34c30a471b643c3d816d59c103cca9))
* **deps:** upgrade SDK toolchains (pnpm, uv, TypeScript 7, Gradle 9, okhttp 5, zod 4) and stop cursor pagination on done ([2b2b3fb](https://github.com/dodopayments/dodopayments-rust/commit/2b2b3fbbaaa19884903f1719d0a03c3773c93582))

## [1.121.1](https://github.com/dodopayments/dodopayments-rust/compare/v1.121.0...v1.121.1) (2026-10-09)


### Bug Fixes

* **deps:** refresh generated SDK dependencies and CI action pins ([2ba0df5](https://github.com/dodopayments/dodopayments-rust/commit/2ba0df52246dc51d06e3bd83116c49910bd8b2ec))
* **deps:** refresh generated SDK dependencies and CI action pins ([e852b28](https://github.com/dodopayments/dodopayments-rust/commit/e852b2805edffb9326e11ab08eff896721483ea6))

## [1.121.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.120.0...v1.121.0) (2026-10-06)


### Features

* **api:** change-plan cancel_older_payment_link and return_url ([6d55b97](https://github.com/dodopayments/dodopayments-rust/commit/6d55b970346c6bf6d3e4098ca6057b892c20ef2b))
* **api:** change-plan cancel_older_payment_link and return_url ([d9e0a97](https://github.com/dodopayments/dodopayments-rust/commit/d9e0a97a9e7fc030edc31c44a7045e1001997425))

## [1.120.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.119.0...v1.120.0) (2026-10-05)


### Features

* **api:** refund network references and subscription cancelled_by ([1148a54](https://github.com/dodopayments/dodopayments-rust/commit/1148a54fa8893f24f68db28158014f12425da187))
* **api:** refund network references and subscription cancelled_by ([d9d7e50](https://github.com/dodopayments/dodopayments-rust/commit/d9d7e506417b4cb6d458c1a653481c5d95cc092b))

## [1.119.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.118.0...v1.119.0) (2026-09-25)


### Features

* **api:** add moderation API and multi-subscription payments ([df83dc1](https://github.com/dodopayments/dodopayments-rust/commit/df83dc16d9eb81fd453d81a30e3766d7a7ec7bfb))
* **api:** add moderation API and multi-subscription payments ([bed0550](https://github.com/dodopayments/dodopayments-rust/commit/bed05504923601c3d904a38da377cb8d13b21a0d))

## [1.118.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.117.0...v1.118.0) (2026-09-18)


### Features

* **api:** tax id checkout flag, ledger event types, email policy fields ([9d1afe4](https://github.com/dodopayments/dodopayments-rust/commit/9d1afe45bfbfacd949eceda6f7196a0bad52e81c))
* **api:** tax id checkout flag, ledger event types, email policy fields ([329185d](https://github.com/dodopayments/dodopayments-rust/commit/329185d8edbca62b9195ae2827fb7776b004e86c))


### Chores

* add Dependabot config for GitHub Actions ([#54](https://github.com/dodopayments/dodopayments-rust/issues/54)) ([0cc6a09](https://github.com/dodopayments/dodopayments-rust/commit/0cc6a0981a5365dc4942544da2c8acb5a5f802b8))

## [1.117.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.116.0...v1.117.0) (2026-09-10)


### Features

* **api:** add customer email logs ([83a8260](https://github.com/dodopayments/dodopayments-rust/commit/83a8260b09b9faf8894ddd61b99ff4e5d52e2e15))
* **api:** add customer email logs ([f28b132](https://github.com/dodopayments/dodopayments-rust/commit/f28b13213c04afb8a86087768412e5366402f778))

## [1.116.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.115.0...v1.116.0) (2026-09-01)


### Features

* **api:** add customer blocklist and manual payment retry ([d3db429](https://github.com/dodopayments/dodopayments-rust/commit/d3db429bc610af9f97ef46a7ac7d884d949dea2e))
* **api:** add customer blocklist and manual payment retry ([6be5c45](https://github.com/dodopayments/dodopayments-rust/commit/6be5c45cdcdb228964da6c211a8fa144832a051b))

## [1.115.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.114.0...v1.115.0) (2026-08-24)


### Features

* **api:** return checkout handles from subscription change-plan ([5d88fdc](https://github.com/dodopayments/dodopayments-rust/commit/5d88fdc547e2ac90b80322c03c02ac99d7065564))
* **api:** return checkout handles from subscription change-plan ([a99f880](https://github.com/dodopayments/dodopayments-rust/commit/a99f880d7edd501b7dc21bdcf3fa26f5e15f2592))

## [1.114.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.113.0...v1.114.0) (2026-08-17)


### Features

* **api:** add brand archive endpoint ([d609a08](https://github.com/dodopayments/dodopayments-rust/commit/d609a08039ba4f463dad79d66ebef518335d01b6))
* **api:** add brand archive endpoint ([4fd3198](https://github.com/dodopayments/dodopayments-rust/commit/4fd3198b8d9ba6788da82aeabe21058eb0b3c18f))

## [1.113.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.112.0...v1.113.0) (2026-08-13)


### Features

* **api:** add subscription pause/unpause ([83fc284](https://github.com/dodopayments/dodopayments-rust/commit/83fc284729f029342326ad4f6d481813b4f56e38))
* **api:** add subscription pause/unpause ([9fcffe3](https://github.com/dodopayments/dodopayments-rust/commit/9fcffe3d9e90ce58a0a88d1ca9bbc480c256aab9))

## [1.112.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.111.0...v1.112.0) (2026-08-05)


### Features

* **api:** add addon single_quantity_price and live_tutoring tax category ([3603699](https://github.com/dodopayments/dodopayments-rust/commit/3603699497eda30de1e54b69068042ce185803d9))
* **api:** add addon single_quantity_price and live_tutoring tax category ([569f6e8](https://github.com/dodopayments/dodopayments-rust/commit/569f6e8c5c07e1ad069d3ccb1de4ad51a45ba41b))

## [1.111.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.110.0...v1.111.0) (2026-07-31)


### Features

* **api:** add payout webhook events and remove payment failure_details ([3a6da3c](https://github.com/dodopayments/dodopayments-rust/commit/3a6da3cac4fcd97926e51d38080912704040662f))
* **api:** add payout webhook events and remove payment failure_details ([3a24cc0](https://github.com/dodopayments/dodopayments-rust/commit/3a24cc003bb237888f0646b8ce383b715455a504))

## [1.110.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.109.1...v1.110.0) (2026-07-24)


### Features

* **api:** add discount customers endpoints, trial support, currency options, and failure details ([cc40660](https://github.com/dodopayments/dodopayments-rust/commit/cc40660d35da94e24785d372ad39ede0cffd16e6))
* **api:** add discount customers endpoints, trial support, currency options, and failure details ([52a3e6c](https://github.com/dodopayments/dodopayments-rust/commit/52a3e6c459501ec254c289e64af6422555c86809))

## [1.109.1](https://github.com/dodopayments/dodopayments-rust/compare/v1.109.0...v1.109.1) (2026-07-09)


### Bug Fixes

* **api:** add subscription.update_payment_method webhook and payment-method fields ([778d00e](https://github.com/dodopayments/dodopayments-rust/commit/778d00e5de82fb9383f0a1077f982bec1f0920a0))
* **api:** add subscription.update_payment_method webhook and payment-method fields ([5ade290](https://github.com/dodopayments/dodopayments-rust/commit/5ade29058320297751eb6bfa051ea5b154ac68ea))

## [1.109.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.108.0...v1.109.0) (2026-07-06)


### Features

* **api:** add subscription period override fields to subscription update ([e94f46d](https://github.com/dodopayments/dodopayments-rust/commit/e94f46d0cea44a43b46517196d62334bed6506ce))
* **api:** add subscription period override fields to subscription update ([08b7919](https://github.com/dodopayments/dodopayments-rust/commit/08b7919f97b23d4bca17bedc9e3b17933751213e))

## [1.108.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.107.1...v1.108.0) (2026-07-04)


### Features

* **api:** register Feature/FeatureType models and expose customer entitlement-grants list endpoint ([7c97d23](https://github.com/dodopayments/dodopayments-rust/commit/7c97d230917ac22a148008dbfd0780ff4d30f79c))
* **api:** register Feature/FeatureType models and expose customer entitlement-grants list endpoint ([9c794df](https://github.com/dodopayments/dodopayments-rust/commit/9c794df6f11b79e41fb27977a89cc7f15f36ed0a))

## [1.107.1](https://github.com/dodopayments/dodopayments-rust/compare/v1.107.0...v1.107.1) (2026-06-27)


### Bug Fixes

* **api:** add allow_editing_addons checkout flag and refine schema descriptions ([8059f23](https://github.com/dodopayments/dodopayments-rust/commit/8059f23bfbd88ced9cca601fa1347f3bfb7f3d62))
* **api:** add allow_editing_addons checkout flag and refine schema descriptions ([db1f242](https://github.com/dodopayments/dodopayments-rust/commit/db1f2425f5e8913fd83c14bbc639759b6056a035))

## [1.107.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.106.0...v1.107.0) (2026-06-23)


### Features

* **api:** regenerate SDK from latest OpenAPI spec ([1e8fe02](https://github.com/dodopayments/dodopayments-rust/commit/1e8fe027f28ecfd8e98b6608e4a1525a58ccdc74))
* **api:** regenerate SDK from latest OpenAPI spec ([433dc1b](https://github.com/dodopayments/dodopayments-rust/commit/433dc1b77231e9dfaa673e3dd6e21e7e97263dc1))

## [1.106.0](https://github.com/dodopayments/dodopayments-rust/compare/v1.105.2...v1.106.0) (2026-06-19)


### Features

* **api:** regenerate SDK from latest OpenAPI spec ([3ceb106](https://github.com/dodopayments/dodopayments-rust/commit/3ceb106997c9b3c3be2f7174ec98199464ebcefe))
* **api:** regenerate SDK from latest OpenAPI spec ([097cdf9](https://github.com/dodopayments/dodopayments-rust/commit/097cdf923963a432607c7c2d7f3b3479413a241a))

## [1.105.2](https://github.com/dodopayments/dodopayments-rust/compare/v1.105.1...v1.105.2) (2026-06-18)


### ⚠ BREAKING CHANGES

* **rust:** flat positional methods (e.g. client.credit_entitlements_balances_create_ledger_entry(..)) are replaced by the fluent builder API; all call sites must migrate.

### Features

* **rust:** fluent resource-chain builder API ([53cba1f](https://github.com/dodopayments/dodopayments-rust/commit/53cba1f65dcfa27c2cf99ac76e9a4520c684bda9))

## [1.105.1](https://github.com/dodopayments/dodopayments-rust/compare/v1.105.0...v1.105.1) (2026-06-17)


### Features

* **rust:** test-mode Environment support and binary response decoding ([#14](https://github.com/dodopayments/dodopayments-rust/issues/14)) ([f289dc2](https://github.com/dodopayments/dodopayments-rust/commit/f289dc22e3fc3df1790194df38501f0e2e95c8a4))


### Chores

* release rust SDK as 1.105.1 ([b7583ca](https://github.com/dodopayments/dodopayments-rust/commit/b7583ca25c32f2490e3df3610569ca3057d57f38))


### Documentation

* align generated README with released version 1.105.0 ([#6](https://github.com/dodopayments/dodopayments-rust/issues/6)) ([57d0638](https://github.com/dodopayments/dodopayments-rust/commit/57d063898cd46c585b511c5aca95b5d4813c8957))

## [1.105.0](https://github.com/dodopayments/dodopayments-rust/compare/v0.1.0...v1.105.0) (2026-06-17)


### Chores

* align version with API line (1.105.0) ([f52def9](https://github.com/dodopayments/dodopayments-rust/commit/f52def92d73d72801a16708d10612e68bb734e98))

## [0.1.0](https://github.com/dodopayments/dodopayments-rust/compare/v0.0.1...v0.1.0) (2026-06-16)


### Features

* **api:** add tax_id_business_name and tax_id_format_name to CalculateSessionResponse ([060b310](https://github.com/dodopayments/dodopayments-rust/commit/060b31096d83ffd73e33fde9d346a3fd20b5431a))

## Changelog
