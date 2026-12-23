# Changelog

## [1.0.1](https://github.com/fulldecent/zellij-compact-bar-ng/compare/v1.0.0...v1.0.1) (2026-12-23)


### Bug Fixes

* defer the skipped-release check while publication is pending ([95fda6e](https://github.com/fulldecent/zellij-compact-bar-ng/commit/95fda6ef72503e40ee7fb3b1d2ef4a41a79ffc9e))
* scope the skipped-release check to main ([5f68fde](https://github.com/fulldecent/zellij-compact-bar-ng/commit/5f68fdea8c89eaca3cb6fce6a1518b015f2df6e0))
* tighten the skipped-release check ([8279843](https://github.com/fulldecent/zellij-compact-bar-ng/commit/8279843b40325c91899023996e34d65d6b7476e8))

## [1.1.0](https://github.com/fulldecent/zellij-compact-bar-ng/compare/v1.0.0...v1.1.0) (2026-12-23)


### Features

* drag a tab to a new position. ([4b00933](https://github.com/fulldecent/zellij-compact-bar-ng/commit/4b009339d0b3386111c7ea7ef145f8b06befd1ca))


### Bug Fixes

* keep an ordinary click, and switch only after the move lands. ([849f08d](https://github.com/fulldecent/zellij-compact-bar-ng/commit/849f08d87abbe1923550a8e374a02c028fd163bc))

## [1.0.0](https://github.com/fulldecent/zellij-compact-bar-ng/compare/v0.2.1...v1.0.0) (2026-12-02)


### Features

* attest the download URL and the latest manifest ([52018ac](https://github.com/fulldecent/zellij-compact-bar-ng/commit/52018acee1efd387a0d0b310785b066625481c47))
* open or rename a tab on double-click ([3e24004](https://github.com/fulldecent/zellij-compact-bar-ng/commit/3e24004d7f78810002d6065414304a279fd2c627))
* open or rename a tab on double-click ([bd75e85](https://github.com/fulldecent/zellij-compact-bar-ng/commit/bd75e85eedc58891e753924f6ca5e0db98c8a7c7))
* paint hover from the theme ribbon ([f500a48](https://github.com/fulldecent/zellij-compact-bar-ng/commit/f500a48162a0b65a21eee4fe15178e14e1a0a266))
* paint hover from the theme ribbon ([2fe3bea](https://github.com/fulldecent/zellij-compact-bar-ng/commit/2fe3bea9adbb55da564639e0371965dca8d95bd3))


### Bug Fixes

* close a click on the tab that was pressed ([7807344](https://github.com/fulldecent/zellij-compact-bar-ng/commit/7807344f18c2624287f4840dbadb95444f982b90))
* drop a deferred tab switch when a double-click navigates ([6239a14](https://github.com/fulldecent/zellij-compact-bar-ng/commit/6239a140dc785637f67d92e1ba4e310e0aeebd51))
* guard draft recovery against the wrong release ([f17c56a](https://github.com/fulldecent/zellij-compact-bar-ng/commit/f17c56ad184befb884deb915824603479b2b11e8))
* honor the host double-click and one control action ([e5aa883](https://github.com/fulldecent/zellij-compact-bar-ng/commit/e5aa88314fa1cb3395edfb6f3ca2fac10cc263fd))
* keep a double-click on the press that started it ([fa611fc](https://github.com/fulldecent/zellij-compact-bar-ng/commit/fa611fcd8e79c9625bb9034229b8e0807a87c41f))
* keep a held control through a double-click ([939b378](https://github.com/fulldecent/zellij-compact-bar-ng/commit/939b378c4e640414a7b037c376f0d1c6858c1645))
* keep a tab selection when its column is clicked again ([bf7b1b3](https://github.com/fulldecent/zellij-compact-bar-ng/commit/bf7b1b33422f78ef90fb2f6a18bcb8882d65a12b))
* keep a tab selection when the second click lands on empty space ([0d54e4e](https://github.com/fulldecent/zellij-compact-bar-ng/commit/0d54e4e610f925d13875393fa2c0eb6934ad063e))
* keep the first click through a double-click ([e861e06](https://github.com/fulldecent/zellij-compact-bar-ng/commit/e861e06e2a68efba97f947b2244c37379b4c406e))
* make the latest reference a valid resource descriptor ([289d2cd](https://github.com/fulldecent/zellij-compact-bar-ng/commit/289d2cd22ae12b7cd3fa8fde743bec15d9019f85))
* open one tab when a third press completes the pair ([b60ae08](https://github.com/fulldecent/zellij-compact-bar-ng/commit/b60ae0891d4081975b946c5eb36db889f9969610))
* page through stored bundles and keep a valid draft ([e1ad5dc](https://github.com/fulldecent/zellij-compact-bar-ng/commit/e1ad5dca3d306af6fb8e3bd9337cff18b6f1de13))
* paint plus hover text from the theme ribbon ([d165d6e](https://github.com/fulldecent/zellij-compact-bar-ng/commit/d165d6e81d914eb7f6b41aeeaedaf633a6391505))
* pair clicks the way the host counts them ([ef7e234](https://github.com/fulldecent/zellij-compact-bar-ng/commit/ef7e2347e9453cd3194cdf5cb29d9d8e01725b73))
* publish a recovered draft on the verified commit ([d46743a](https://github.com/fulldecent/zellij-compact-bar-ng/commit/d46743a4a5211a95fc843b59dad300b4df5e8bfd))
* publish a verified draft and delete a broken one ([3faa303](https://github.com/fulldecent/zellij-compact-bar-ng/commit/3faa303f60196a47d5a7f3abcac6ed111e2fe21e))
* publish the release before storing its attestations ([5789429](https://github.com/fulldecent/zellij-compact-bar-ng/commit/57894297901255cc4b99d4cfffd2a3b3a3ba9b44))
* recover a draft before its tag exists ([ec1c95b](https://github.com/fulldecent/zellij-compact-bar-ng/commit/ec1c95b1f6b896def1004826ce4da072672080d3))
* require the stored attestation to match the local bundle ([6d09e5e](https://github.com/fulldecent/zellij-compact-bar-ng/commit/6d09e5e7c1089cddd74ed81dc3afa749e838e788))
* resume attestation upload from the published sidecar ([0a0ac51](https://github.com/fulldecent/zellij-compact-bar-ng/commit/0a0ac51b98447b74e053054acc01b017e81eec5e))
* run a deferred control click when the next press is its own ([6f40950](https://github.com/fulldecent/zellij-compact-bar-ng/commit/6f409502c2b3bf0a11c09760041bace96ccc96c6))
* run a held new tab when the next press is outside the host window ([53c0eac](https://github.com/fulldecent/zellij-compact-bar-ng/commit/53c0eacc284932a22624f81f6f43e741b8c949bb))


### Miscellaneous Chores

* set the next release to 1.0.0 ([c589a60](https://github.com/fulldecent/zellij-compact-bar-ng/commit/c589a6098e912e333e217d516cc68f42a0e62b81))

## [0.2.1](https://github.com/fulldecent/zellij-compact-bar-ng/compare/v0.2.0...v0.2.1) (2026-11-19)


### Bug Fixes

* install the toolchain before selecting cargo ([c003fb6](https://github.com/fulldecent/zellij-compact-bar-ng/commit/c003fb6086764eaa5e84c56b192e3c02563779e0))
* keep one space on each side of a labeled chip ([3d14751](https://github.com/fulldecent/zellij-compact-bar-ng/commit/3d147518f9bc89e8dda8276b9490804fefad94df))
* keep rename controls when the title fills the wider budget ([d1129b3](https://github.com/fulldecent/zellij-compact-bar-ng/commit/d1129b3c0a334a770f097cfca6e861f666d239e4))
* keep the space before ESC when the help title is hidden ([4abe802](https://github.com/fulldecent/zellij-compact-bar-ng/commit/4abe802ef067e61e1051fb31b90deedf02606f90))
* reverse labeled chips and drop the repeated mode name ([ff4555f](https://github.com/fulldecent/zellij-compact-bar-ng/commit/ff4555f7107ff5555033920c2fc3ea76be873b42))
* stop the snapshot script when rustup which fails ([72dc688](https://github.com/fulldecent/zellij-compact-bar-ng/commit/72dc68830f132cbd2700df517517f92af844e1aa))

## [0.2.0](https://github.com/fulldecent/zellij-compact-bar-ng/compare/v0.1.0...v0.2.0) (2026-11-16)


### Features

* paint tab ribbons from the theme ([454e7fd](https://github.com/fulldecent/zellij-compact-bar-ng/commit/454e7fd74449a66ca6557c66319f57370a1f810a))
* paint tab ribbons from the theme ([b5a5353](https://github.com/fulldecent/zellij-compact-bar-ng/commit/b5a5353465b887b2f434aea2a47d332f7e3e9697))

## 0.1.0 (2026-11-14)


### Features

* add first implementation ([0818d05](https://github.com/fulldecent/zellij-compact-bar-ng/commit/0818d05ed4d8a3769e84f34aa195da711db36c81))

## Changelog

## Unreleased

- A labeled chip reverses the key and the name together on hover. Exactly one space on each side is part of that target, including the space in front of the first chip. A key with no name is reversed, and it turns normal on hover. Letter combos such as `HJKL` still click one glyph.
- The hint block does not repeat the mode name. `PANE`, `TAB`, `RESIZE`, `MOVE`, `SCROLL`, and `SESSION` stay on the left. Scroll's word is `SCROLL`. Session's word is `SESSION`.
- One row: Zellij, the session name, the compact-bar mode, ribbon tabs, two spaces, and the status hints.
- The hint block has no `Ctrl +` label and no Alt group. It is as wide as the hints it shows.
- Tab names stay whole. The hint block shortens first.
