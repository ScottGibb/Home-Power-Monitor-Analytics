# Changelog

## [0.2.2](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/compare/v0.2.1...v0.2.2) (2027-01-01)


### Bug Fixes

* **deps:** Bump serde from 1.0.229 to 1.0.230 ([a5eb9b6](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/a5eb9b64dec309f6d00f05fb205fae8593aac3f7))
* **deps:** Bump serde_json from 1.0.154 to 1.0.157 ([3b2def8](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/3b2def8a098c59098c4f7db5d7c55d7a7106056e))
* **deps:** Bump serde_with from 3.22.0 to 3.25.0 ([120ecb7](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/120ecb7561ef1bf4b9237201b397ad8da1ae58b8))

## [0.2.1](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/compare/v0.2.0...v0.2.1) (2026-12-23)

### Bug Fixes

* **deps:** Bump sqlx from 0.9.0 to 0.9.1 ([3e9717b](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/3e9717b2bc501630b33717a859c54ba972206242))
* **deps:** Bump tokio from 1.54.2 to 1.55.0 ([45cb68c](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/45cb68c02c9c8671ac21936f253a5369b857bc31))
* **deps:** Bump tracing-subscriber from 0.3.23 to 0.3.24 ([f7b0c02](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/f7b0c02fd67a4e274b7566cac9769b9a29272eb3))

## [0.2.0](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/compare/v0.1.1...v0.2.0) (2026-12-23)

### Features

* add local Compose example with upstream PostgreSQL migrations ([e5fe241](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/e5fe241cd52f78f7e554520f719915f5ac3d2698))

### Bug Fixes

* **deps:** Bump rmcp from 3.5.1 to 3.16.0 ([8159490](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/81594904a7e7bfe300a82848178a3531f67af3ad))
* **deps:** Bump schemars from 1.2.2 to 1.2.3 ([83d0ff5](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/83d0ff5dcad915de71e0b55765d74fe91a54bbc0))
* **deps:** Bump tokio from 1.53.1 to 1.54.2 ([3db5673](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/3db5673155f874fc0045b6c85f218cd16c12bf21))

## [0.1.1](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/compare/v0.1.0...v0.1.1) (2026-12-22)

### Bug Fixes

* **docker:** pin Bookworm package series and use the analytics UID ([17537ad](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/17537ade3a479e94af6d08339741dfa002d425eb))
* **nix:** limit flake outputs to platforms supported by pinned Nixpkgs ([69e2d63](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/69e2d639b26df2ad0c88eeef8ad1bff3392acf7d))

## 0.1.0 (2026-12-08)

### Features

* add better error handling ([0750f34](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/0750f3466c4a5a201426ab4538fd7f97d6a7f0e6))
* add deps ([1601ca2](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/1601ca20274ac838ccda63f086470f25c8e67fa6))
* add deps that might be needed ([e1206c6](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/e1206c67886c77e44aa6b9af64b89d11c996b46b))
* add device coverage and missing data endpoints ([40a930e](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/40a930ebba323a1dd0c2fb368f81ce596fcd430a))
* add devices end point ([49acb4a](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/49acb4a03ed088ef78b86336bc0a7e77abb7331c))
* add energy analytics endpoints with coverage quality ([eabde73](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/eabde7329638a1e771cfc4951075a857ac7e0f3d))
* add flake ([a6bb003](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/a6bb0030de2ee86c9d82012c7fec60c701ededba))
* add Get Endpoint for version ([e4d5f2f](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/e4d5f2f7dbaa1fa12bc835063de8c712e476becd))
* add get energy by time frame functionality ([cd7bcdb](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/cd7bcdb5dcac85d467b8459a14f8e34b3e00e56d))
* add get_device_by_id endpoint ([1b3e0a2](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/1b3e0a2ca0b1ef877e7d3b3e93e2cfd32c17c09f))
* add Health Endpoint ([bdc4746](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/bdc474657d0f65e1138ce173c73041ba236a7ad2))
* add lint settings ([5daa9aa](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/5daa9aa50fa8c2489fc14c26ce2c85b5c02c06ae))
* add megalinter skills ([9ea8f4d](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/9ea8f4d11d3dff76bb1dd30a853d60acc5dea3ce))
* add paginated readings and power analytics endpoints ([f2f0e48](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/f2f0e486e0fbef9822b2bfd5d3040d7df423d736))
* add ready endpoint ([75156d0](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/75156d04b13065a957b2908aaf3bdb2ad99470a3))
* add some more lints ([c1c1982](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/c1c1982277feb2e3f79bfe363400c5480d0a6cf7))
* calculate costs from supplied tariff and standing charge ([0e29d73](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/0e29d731956d5798d0d4db4a9fcbaa899b758101))
* **example:** add json pretty print ([b9f1029](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/b9f1029c7b85664ebd32167853ef55dc1393a93b))
* expose analytics and live readings through MCP ([772bf71](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/772bf716d9327b39f48de756fdf7523a09f84a19))
* first commit ([478f5e0](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/478f5e0b7c1ce3acf31eadd9e1bed55e63aa9257))
* relay live home power monitor readings ([ec725cb](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/ec725cb20d13b096807aaa713a6ace9544eb7054))

### Bug Fixes

* **deps:** bump serde_json from 1.0.151 to 1.0.154 ([901a687](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/901a687ae9c68184a595eeeb75c0d038edb87580))
* example name ([3955152](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/39551525ebc74433911114cff9c347975a23524a))
* examples ([7918fcb](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/7918fcbc9e2d12c46267034723d71b0380a5b85b))
* examples ([f1fc8f7](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/f1fc8f74837b659965b518686e56cfa8ebcd651d))
* gitignore ([0dff8d5](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/0dff8d5518299248fcd2057a9586b15fd41fc1fc))
* gitignore for macos ([10cea4f](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/10cea4f36d3332309f95a1e0810c6b7ec3f2c889))
* nix flake ([a91e7f4](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/a91e7f454508b4d1edc96464532ce91c2f06252f))
* remove invalid setting ([b6a8c99](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/b6a8c99cb0f61c52849c00feed9ca21d297c1f71))
* sql formatter ([bebafaf](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/bebafaf914dc7f8eb41a7036e3ef2cd144de179a))
* update query using sqlx prepare ([d62f021](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/d62f021e267f89f879e166933510ea7cfd563a95))
* vscode rust analyser issues ([b744981](https://github.com/ScottGibb/Home-Power-Monitor-Analytics/commit/b74498125b0b2ba623242afb14c1f28f8ca16869))
