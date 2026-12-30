# Changelog

## [0.45.0](https://github.com/cooklang/cookcli/compare/v0.44.0...v0.45.0) (2026-12-30)


### Features

* **i18n:** add Turkish (tr-TR) UI locale ([#947](https://github.com/cooklang/cookcli/issues/947)) ([c79221c](https://github.com/cooklang/cookcli/commit/c79221cd2fd313f4b262a061c81304795c1cd96f))
* **server:** limit repeated sign-ins and idle connections ([723ada1](https://github.com/cooklang/cookcli/commit/723ada1047d0a1e6ee1428ba2ede612da4471ac9))
* **server:** make room when many connections are open ([6dc670b](https://github.com/cooklang/cookcli/commit/6dc670b3bda3cd1006cd9a788c9cb466b994208e))
* **sync:** link cook.md from the server's own computer ([a05b58b](https://github.com/cooklang/cookcli/commit/a05b58b677ea9ba01c7a3da58b8c94208aa644c9))


### Bug Fixes

* **pantry:** see the items of a section written inline ([#948](https://github.com/cooklang/cookcli/issues/948)) ([ea738e5](https://github.com/cooklang/cookcli/commit/ea738e59edb6b2bc4b1e230fe36acf176434ecd9))
* **server:** stricter path, search and startup checks ([f858979](https://github.com/cooklang/cookcli/commit/f858979fee3b9f231f18fd3187406b49826930d5))
* **web:** keep buttons, titles and ingredient names on a small phone's screen ([#950](https://github.com/cooklang/cookcli/issues/950)) ([6b8bbd1](https://github.com/cooklang/cookcli/commit/6b8bbd11798473c670509e3613ec5f00114ab4a1))
* **web:** keep the nutrition ring inside its box and tell its slices apart ([#949](https://github.com/cooklang/cookcli/issues/949)) ([bc56456](https://github.com/cooklang/cookcli/commit/bc56456c4e14967d1cc6ae81f516a61161551753))

## [0.44.0](https://github.com/cooklang/cookcli/compare/v0.43.1...v0.44.0) (2026-12-28)


### Features

* **format:** read nutrition by standard from data files ([#916](https://github.com/cooklang/cookcli/issues/916)) ([f73adbf](https://github.com/cooklang/cookcli/commit/f73adbf636590c2d1e587327588426113fda9eb6))
* **recipe:** print headings in the user's language ([#924](https://github.com/cooklang/cookcli/issues/924)) ([2f81d75](https://github.com/cooklang/cookcli/commit/2f81d75dd64b86bb6b676e5985e64e12d72b3e49))
* **web:** choose the nutrition standard ([#918](https://github.com/cooklang/cookcli/issues/918)) ([b11e6d4](https://github.com/cooklang/cookcli/commit/b11e6d413ef8b0aadff5b8e45c1284a4d54bf4cc))
* **web:** nutrition dashboard on recipe pages and cards ([#917](https://github.com/cooklang/cookcli/issues/917)) ([dc18917](https://github.com/cooklang/cookcli/commit/dc18917555d8149908bc194005f7c16dbc8dd03a))
* **web:** show list and mapping metadata as family chips ([#914](https://github.com/cooklang/cookcli/issues/914)) ([823d7af](https://github.com/cooklang/cookcli/commit/823d7af00f1696007ed5aa684a0d0c12229687bb))
* **web:** show optional ingredients at the step level ([#502](https://github.com/cooklang/cookcli/issues/502)) ([b33edcc](https://github.com/cooklang/cookcli/commit/b33edcc86319cd7cb8946e8b6f8a0f65860cdb32))


### Bug Fixes

* **format:** don't export an unrelated flat key as nutrition ([#933](https://github.com/cooklang/cookcli/issues/933)) ([49cb821](https://github.com/cooklang/cookcli/commit/49cb821d99316f1515ebc9781a8c52673f70aedf))
* **format:** keep cookware notes in cooklang output ([#928](https://github.com/cooklang/cookcli/issues/928)) ([58a1828](https://github.com/cooklang/cookcli/commit/58a1828cd34d97e53c7ebd72cf3b672da6f2eff2))
* **format:** print named timers as text in every output ([#931](https://github.com/cooklang/cookcli/issues/931)) ([e363d45](https://github.com/cooklang/cookcli/commit/e363d454169b688ed73a9d8bfe617a062ffcf4dc)), closes [#930](https://github.com/cooklang/cookcli/issues/930)
* **format:** write LaTeX that compiles for notes and fractions ([#935](https://github.com/cooklang/cookcli/issues/935)) ([e760bae](https://github.com/cooklang/cookcli/commit/e760bae5deb450831c40e65124d60d2c16c194ad))
* **lsp:** stop reporting every timer unit as unknown ([#929](https://github.com/cooklang/cookcli/issues/929)) ([1324be9](https://github.com/cooklang/cookcli/commit/1324be9cc3e71642904f2c3f49341af2209ccad4))
* **server:** answer missing recipes and folders with 404, not 200 ([#915](https://github.com/cooklang/cookcli/issues/915)) ([6194ba6](https://github.com/cooklang/cookcli/commit/6194ba6941296160f9ee9e08c08df37609b9c1e3))
* **server:** keep hidden and linked-out folders off the folder pages ([#925](https://github.com/cooklang/cookcli/issues/925)) ([4be0a01](https://github.com/cooklang/cookcli/commit/4be0a019f69e2f01557ac2ba10c6118674ce10d6))
* **server:** use a pantry created while the server is running ([#926](https://github.com/cooklang/cookcli/issues/926)) ([4b293a5](https://github.com/cooklang/cookcli/commit/4b293a5003af0c12b8cd964b5b3859d798d990d4))
* **shopping-list:** expand directories whose name contains a colon ([#908](https://github.com/cooklang/cookcli/issues/908)) ([8bce476](https://github.com/cooklang/cookcli/commit/8bce476b588b0e90207bf2c4f82b59e5e42dc0c7))
* **shopping-list:** infer the output format from every documented -o extension ([#912](https://github.com/cooklang/cookcli/issues/912)) ([0a2a6a7](https://github.com/cooklang/cookcli/commit/0a2a6a74c63e60c7a7c719f62ef5ab9e3c52791c)), closes [#909](https://github.com/cooklang/cookcli/issues/909)
* **shopping-list:** store and expand accepted optional recipe references separately ([#867](https://github.com/cooklang/cookcli/issues/867)) ([a9b83b3](https://github.com/cooklang/cookcli/commit/a9b83b3e97aa46e5c4e78a131553807b96ba6e1a))
* **web:** keep recipe lines inside the day cards of a meal plan ([#920](https://github.com/cooklang/cookcli/issues/920)) ([ecc0854](https://github.com/cooklang/cookcli/commit/ecc0854bbeca3be66b5ede3913f1275946d078f5))
* **web:** keep the nutrition bubble open when the keyboard scrolls the page ([#944](https://github.com/cooklang/cookcli/issues/944)) ([1a4a9de](https://github.com/cooklang/cookcli/commit/1a4a9de89b7dfcea66cf2d875c900ae3275b6023))
* **web:** link a recipe that fails to parse to the editor ([#923](https://github.com/cooklang/cookcli/issues/923)) ([67037d5](https://github.com/cooklang/cookcli/commit/67037d5ee4dbe6bf91f808fd036ef38d4ea40588))
* **web:** make "Written for N servings" readable in the light theme ([#919](https://github.com/cooklang/cookcli/issues/919)) ([3a2ac92](https://github.com/cooklang/cookcli/commit/3a2ac924a1a239a58da167a55a68b555fcb9f31a))
* **web:** restore the scroll position before the first paint after a scale change ([#913](https://github.com/cooklang/cookcli/issues/913)) ([a373d20](https://github.com/cooklang/cookcli/commit/a373d206f68b3d5dc3ce5bc3ab775854fce0b8f3))

## [0.43.1](https://github.com/cooklang/cookcli/compare/v0.43.0...v0.43.1) (2026-12-19)


### Bug Fixes

* **sync:** keep photos of types an older sync client does not list ([#907](https://github.com/cooklang/cookcli/issues/907)) ([9c0e92e](https://github.com/cooklang/cookcli/commit/9c0e92e2f249d9e000325e7d2562189bfdcdf3c6))
* **web:** render &gt; notes in menus as notes ([#905](https://github.com/cooklang/cookcli/issues/905)) ([3b7a1ab](https://github.com/cooklang/cookcli/commit/3b7a1ab6cabdbc3a60410719060f4f917b417b5e))

## [0.43.0](https://github.com/cooklang/cookcli/compare/v0.42.0...v0.43.0) (2026-12-14)


### Features

* **i18n:** add Arabic (ar-SA) UI locale ([#894](https://github.com/cooklang/cookcli/issues/894)) ([65f51a5](https://github.com/cooklang/cookcli/commit/65f51a5523ca1ae20a7b893748ad32d57dfe340f))
* **i18n:** add Czech (cs-CZ) UI locale ([#893](https://github.com/cooklang/cookcli/issues/893)) ([b17d625](https://github.com/cooklang/cookcli/commit/b17d625bb8e7cd4d2619b77a60cfa54b89f54b95))
* **i18n:** add Simplified Chinese (zh-CN) UI locale ([#892](https://github.com/cooklang/cookcli/issues/892)) ([189f27f](https://github.com/cooklang/cookcli/commit/189f27f62f2c766ee969ff9361d18007b8dc432a))
* **web:** fit the recipe listing's actions on the title line ([#896](https://github.com/cooklang/cookcli/issues/896)) ([4015ea3](https://github.com/cooklang/cookcli/commit/4015ea3505f8f797efb73711c1cae7522678a8ec))


### Bug Fixes

* **editor:** draw language-server diagnostics when they arrive ([#886](https://github.com/cooklang/cookcli/issues/886)) ([83feab9](https://github.com/cooklang/cookcli/commit/83feab96a1a632afffe9838e0e8bbbc268dd7ef2))
* **import:** cooklang-import 0.13.5, amounts in two units as two tags ([#881](https://github.com/cooklang/cookcli/issues/881)) ([6ca22e8](https://github.com/cooklang/cookcli/commit/6ca22e8ee61bde2062d6e4204ff48af3ceba9d51))
* **report:** seeded cost template prices what it can and flags the rest ([#895](https://github.com/cooklang/cookcli/issues/895)) ([2bdb328](https://github.com/cooklang/cookcli/commit/2bdb328ccc049d3385b355ca3aed09c4d656748c))
* **search:** ignore accents when matching ([#845](https://github.com/cooklang/cookcli/issues/845)) ([d5c0fa5](https://github.com/cooklang/cookcli/commit/d5c0fa56375d1859b79142e1472e1d5e1f0350b2)), closes [#844](https://github.com/cooklang/cookcli/issues/844)
* **server:** keep the cook.md sign-in state away from other sites ([#884](https://github.com/cooklang/cookcli/issues/884)) ([c8c587f](https://github.com/cooklang/cookcli/commit/c8c587f8313cd9d8c8b4d19048506d1c44a423f3))
* **web:** show number and boolean custom metadata as pills ([#839](https://github.com/cooklang/cookcli/issues/839)) ([020370e](https://github.com/cooklang/cookcli/commit/020370e5f0e521708122987e7f08928897bd7dac))

## [0.42.0](https://github.com/cooklang/cookcli/compare/v0.41.1...v0.42.0) (2026-12-01)


### Features

* range quantities scale and add up (cooklang 0.23.0, spec 0011) ([#865](https://github.com/cooklang/cookcli/issues/865)) ([74aa194](https://github.com/cooklang/cookcli/commit/74aa19487ee2c7c2d853a22198d0370c4eb56779))
* **server:** tag pages, so a recipe can belong to several collections ([#795](https://github.com/cooklang/cookcli/issues/795)) ([a0ce37a](https://github.com/cooklang/cookcli/commit/a0ce37aad1dd2eb7a6a06704f323d1b3365c34a2))
* **ui:** show folder.jpg as a folder's picture in the recipe list ([3f31b84](https://github.com/cooklang/cookcli/commit/3f31b84c229a966c2d60a31ecf6455830cce7b2e))
* **ui:** show folder.jpg as a folder's picture in the recipe list ([d0e5fc2](https://github.com/cooklang/cookcli/commit/d0e5fc2df34835eca95af6d83f9328bd668bd100))
* **web:** show recipe notes in cooking mode ([#855](https://github.com/cooklang/cookcli/issues/855)) ([cb41bff](https://github.com/cooklang/cookcli/commit/cb41bff75216231b08c032d2540b017bccfc202d))
* **web:** type, paste and edit items on the shopping list ([#860](https://github.com/cooklang/cookcli/issues/860)) ([b8c68d0](https://github.com/cooklang/cookcli/commit/b8c68d097483691bf4bf5c861653a69a10f860c5))


### Bug Fixes

* **import:** cooklang-import 0.12.0, off the models OpenAI removes on 2027-01-14 ([#834](https://github.com/cooklang/cookcli/issues/834)) ([3804be4](https://github.com/cooklang/cookcli/commit/3804be47b0ce25a3e2bade23a43df4cfd8152413))
* **shopping-list:** count a ring of nested menus once ([#811](https://github.com/cooklang/cookcli/issues/811)) ([c0d798c](https://github.com/cooklang/cookcli/commit/c0d798caa8c6794dc99e9b954fa5fa49c07ec6b0))
* **shopping-list:** store optional amounts exactly, as the apps do ([#870](https://github.com/cooklang/cookcli/issues/870)) ([41e3cb6](https://github.com/cooklang/cookcli/commit/41e3cb6aee42a10aa9749b45d3deb6056c2404e4))
* **ui:** match a folder's picture name in any case ([ad436b3](https://github.com/cooklang/cookcli/commit/ad436b35dbeb685e00f942c35d9e29d0d9115aac))
* **web:** link the source name for nested and flat source metadata ([#853](https://github.com/cooklang/cookcli/issues/853)) ([1dc5f12](https://github.com/cooklang/cookcli/commit/1dc5f12156e0e859513c964881e60bb22be1fb2e)), closes [#848](https://github.com/cooklang/cookcli/issues/848)

## [0.41.1](https://github.com/cooklang/cookcli/compare/v0.41.0...v0.41.1) (2026-11-09)


### Continuous Integration

* **release:** build the Apple Silicon binary on macos-15 ([#831](https://github.com/cooklang/cookcli/issues/831)) ([542275b](https://github.com/cooklang/cookcli/commit/542275bb4c1c744e888c53e785a64e647ccb580a)), closes [#830](https://github.com/cooklang/cookcli/issues/830)

## [0.41.0](https://github.com/cooklang/cookcli/compare/v0.40.0...v0.41.0) (2026-11-07)


### Features

* add some days of a meal plan to the shopping list ([#611](https://github.com/cooklang/cookcli/issues/611)) ([c53c97f](https://github.com/cooklang/cookcli/commit/c53c97f053de7b6dbc4961b28dd3411950c3b525))
* **server:** search results page with recipe cards and pictures ([#829](https://github.com/cooklang/cookcli/issues/829)) ([d94b10f](https://github.com/cooklang/cookcli/commit/d94b10fe2d2dcc76b5087ecab31daa15fad0efb9)), closes [#828](https://github.com/cooklang/cookcli/issues/828)


### Bug Fixes

* **deps:** update self_update to 1.3, so zip moves past its advisories ([#827](https://github.com/cooklang/cookcli/issues/827)) ([d1455f4](https://github.com/cooklang/cookcli/commit/d1455f4f58d88070d7056bbef9080b44f6a0ffe7))
* **i18n:** repair Greek locale on main ([#821](https://github.com/cooklang/cookcli/issues/821)) ([d1b078d](https://github.com/cooklang/cookcli/commit/d1b078deddc01233a955e84825ca6e89922b0724))
* **server:** render cookware notes in web frontend ([#815](https://github.com/cooklang/cookcli/issues/815)) ([79a95f3](https://github.com/cooklang/cookcli/commit/79a95f31149b86a3bc3124dcbf225d5678015f88))

## [0.40.0](https://github.com/cooklang/cookcli/compare/v0.39.0...v0.40.0) (2026-11-03)


### Features

* **i18n:** add Greek translation ([bee3326](https://github.com/cooklang/cookcli/commit/bee3326e76e7847121ce39b84064641e33a671da))


### Bug Fixes

* **aisles:** take no typing or Save in the text tab until the file is in ([#797](https://github.com/cooklang/cookcli/issues/797)) ([dc979e0](https://github.com/cooklang/cookcli/commit/dc979e0ded2e51f346e107258b2cc16d0b9531b2))
* **build:** write the search index in path order ([#807](https://github.com/cooklang/cookcli/issues/807)) ([93b7385](https://github.com/cooklang/cookcli/commit/93b7385df3eb344caf1df9cc8ed53319f3a080cf))
* **editor:** never write back a recipe renamed or deleted in another tab ([#809](https://github.com/cooklang/cookcli/issues/809)) ([df83728](https://github.com/cooklang/cookcli/commit/df83728e08c12630eada2fd1feefd1652545c02f))
* **editor:** send the pending text before asking for completions ([#805](https://github.com/cooklang/cookcli/issues/805)) ([7a2cd0e](https://github.com/cooklang/cookcli/commit/7a2cd0e387c51a51d465c1223c7982229cd29378))
* **editor:** show the save status in the page's language ([d3825e6](https://github.com/cooklang/cookcli/commit/d3825e61f4dc827fcf85bbf104b6dbe69a3dc142))
* empty the checked log on Clear instead of removing it ([#814](https://github.com/cooklang/cookcli/issues/814)) ([88d1c53](https://github.com/cooklang/cookcli/commit/88d1c539247b0f96158c126066c5cd138122db0e))
* keep the shopping list's owner when rewriting it ([#814](https://github.com/cooklang/cookcli/issues/814)) ([2af46db](https://github.com/cooklang/cookcli/commit/2af46dbb0b10a231e07a09bae9aa991504e8e85e))
* list recipes when the collection is on a Windows network drive ([#787](https://github.com/cooklang/cookcli/issues/787)) ([f0b7c94](https://github.com/cooklang/cookcli/commit/f0b7c9491ad55c4e1d80b76e89e60fe76b7c207f))
* recipe and ingredient names in any script ([#803](https://github.com/cooklang/cookcli/issues/803)) ([6d02b05](https://github.com/cooklang/cookcli/commit/6d02b05c5a16316ec1c8aba8feeb2fc87f615d25))
* **server:** keep a file's owner when the server rewrites it ([#814](https://github.com/cooklang/cookcli/issues/814)) ([900149d](https://github.com/cooklang/cookcli/commit/900149dbdb78ea6c658cb1b57a88c1535f23566c))
* **server:** name the language cookie cook_lang so other apps can't shadow it ([#800](https://github.com/cooklang/cookcli/issues/800)) ([af5410f](https://github.com/cooklang/cookcli/commit/af5410fbda1f23d436e23b20194ba06eceb16279)), closes [#799](https://github.com/cooklang/cookcli/issues/799)
* **web:** name every form field and hide decorative icons from screen readers ([#801](https://github.com/cooklang/cookcli/issues/801)) ([cc43366](https://github.com/cooklang/cookcli/commit/cc43366aa1ddcbc42b0d310f51b2d536a03b718f))

## [0.39.0](https://github.com/cooklang/cookcli/compare/v0.38.1...v0.39.0) (2026-10-24)


### ⚠ BREAKING CHANGES

* **release:** the release archives are renamed to cook-<version>-<os>-<arch>[-<libc>]. `cook update` in 0.38 and older looks for `cook-<triple>` and reports "No asset found": install 0.39.0 by hand from the releases page once, and `cook update` works again.

### Features

* a menu can use another menu as one of its meals ([#609](https://github.com/cooklang/cookcli/issues/609)) ([d99192b](https://github.com/cooklang/cookcli/commit/d99192b4c5d39cc48f0d0091ed0fb254add3042e))
* **format:** show exact fractions the same way in every output ([#677](https://github.com/cooklang/cookcli/issues/677)) ([c0f69f6](https://github.com/cooklang/cookcli/commit/c0f69f627e2574410ee3dba1d6484c15e3ecbfcf))
* **pantry:** list items as rows, like the aisle page ([#653](https://github.com/cooklang/cookcli/issues/653)) ([ee335c3](https://github.com/cooklang/cookcli/commit/ee335c33ed10776b926538b5d8a977e936cc9355))
* **pantry:** new sections from Add item, rename sections, edit pantry.conf as text ([#629](https://github.com/cooklang/cookcli/issues/629)) ([2a2ed08](https://github.com/cooklang/cookcli/commit/2a2ed0848a40e8828817f7f8111c99a17b68ad16))
* publish a JSON Feed at feed.json next to the Atom and RSS feeds ([#679](https://github.com/cooklang/cookcli/issues/679)) ([d22424c](https://github.com/cooklang/cookcli/commit/d22424c8eb7f9c59f063962c7c72b2771a3980ea))
* **release:** version the binary archives and name them by platform ([#650](https://github.com/cooklang/cookcli/issues/650)) ([4cede71](https://github.com/cooklang/cookcli/commit/4cede71a02db612db73ecb3cc7bbdaa7b3e26a20))
* **server:** --proxy-strips-prefix for proxies that remove --url-prefix ([#773](https://github.com/cooklang/cookcli/issues/773)) ([5c63947](https://github.com/cooklang/cookcli/commit/5c639476c7e00436f43c6e20a186faa5e553d8e0)), closes [#772](https://github.com/cooklang/cookcli/issues/772)
* **shopping-list:** --from / --to for some days of a menu ([#612](https://github.com/cooklang/cookcli/issues/612)) ([6e22411](https://github.com/cooklang/cookcli/commit/6e224113ed4e8b631f5e3e37d5280ab8546da410))
* **ui:** open sub-recipes and shopping list recipes at their scale ([#686](https://github.com/cooklang/cookcli/issues/686)) ([7c2f48b](https://github.com/cooklang/cookcli/commit/7c2f48b74c0cfb661d2d75fec32d61ce1c36c002))
* **web:** ask before leaving a page with unsaved changes ([#674](https://github.com/cooklang/cookcli/issues/674)) ([845a8f2](https://github.com/cooklang/cookcli/commit/845a8f2d5165701aef6357047cbb46fd4cebd856)), closes [#519](https://github.com/cooklang/cookcli/issues/519)
* **web:** choose optional ingredients for the shopping list ([d3e96bd](https://github.com/cooklang/cookcli/commit/d3e96bdd047be0a39590fe8327a1ec6214ca4476))
* **web:** choose optional ingredients for the shopping list ([d61c42f](https://github.com/cooklang/cookcli/commit/d61c42fc05194da57c8f7a79ba025626c619a760))


### Bug Fixes

* **build:** advertise the web feeds on static pages built with --feed ([#676](https://github.com/cooklang/cookcli/issues/676)) ([94c27e5](https://github.com/cooklang/cookcli/commit/94c27e51845009df4c0625346d8feca9bd9efc1a)), closes [#595](https://github.com/cooklang/cookcli/issues/595)
* **ci:** build the Linux glibc binary in manylinux_2_28 ([#662](https://github.com/cooklang/cookcli/issues/662)) ([aea109c](https://github.com/cooklang/cookcli/commit/aea109c475c9d2cc4a1af23e0344b616c4349ddb))
* **ci:** give each release target its own Rust cache ([#657](https://github.com/cooklang/cookcli/issues/657)) ([459a0e9](https://github.com/cooklang/cookcli/commit/459a0e96bbf865b1a9c7f7daa5e2b4ad903b5b18))
* **cli:** resolve config from -b for every command ([#734](https://github.com/cooklang/cookcli/issues/734)) ([5074ec5](https://github.com/cooklang/cookcli/commit/5074ec5908f5412f7f2cde459e2b6b43a9fff011))
* collapse runs of spaces in names typed for new files ([#768](https://github.com/cooklang/cookcli/issues/768)) ([831d186](https://github.com/cooklang/cookcli/commit/831d1861d225c2aeac1757e2988ff31c6aa2e249))
* **completions:** exit cleanly when the output pipe closes ([4c42a15](https://github.com/cooklang/cookcli/commit/4c42a15acf2ca90620f595de428d4117236bc95a))
* **completions:** exit cleanly when the output pipe closes ([#708](https://github.com/cooklang/cookcli/issues/708)) ([aedc970](https://github.com/cooklang/cookcli/commit/aedc970c63e4a748e17f66da282f62cdc22ea749))
* **core:** drop the spurious servings warning on &gt;&gt; metadata ([#713](https://github.com/cooklang/cookcli/issues/713)) ([#743](https://github.com/cooklang/cookcli/issues/743)) ([8442b2b](https://github.com/cooklang/cookcli/commit/8442b2bc712656e7a49731723167c7067accd716))
* **doctor:** warn once on a unit-less textual timer ([#745](https://github.com/cooklang/cookcli/issues/745)) ([3a4cb02](https://github.com/cooklang/cookcli/commit/3a4cb02a23d8274d04d846562f19ea425796ee49))
* **editor:** close [- -] comments mid-line, highlight quantities ([#663](https://github.com/cooklang/cookcli/issues/663)) ([3506f6a](https://github.com/cooklang/cookcli/commit/3506f6a5f1e442f609053c1cdb2e609edf63b10f))
* **editor:** highlight nameless timers, mid-line comments and escapes like the parser ([#667](https://github.com/cooklang/cookcli/issues/667)) ([2700d3d](https://github.com/cooklang/cookcli/commit/2700d3d6acfecca2dbff330dfe7e5e90f6198828))
* **format:** don't split hyphenated words when wrapping cooklang ([#700](https://github.com/cooklang/cookcli/issues/700)) ([#735](https://github.com/cooklang/cookcli/issues/735)) ([41e5ad9](https://github.com/cooklang/cookcli/commit/41e5ad944d18d89ea864b6fc0aa1690454926b3d))
* **format:** escape a literal backslash as \textbackslash{} in LaTeX ([#744](https://github.com/cooklang/cookcli/issues/744)) ([4448e2b](https://github.com/cooklang/cookcli/commit/4448e2b5458f97180b302c3779024cb26c7fcb93))
* **format:** escape for typst string literals, not markup ([#739](https://github.com/cooklang/cookcli/issues/739)) ([b0e62ff](https://github.com/cooklang/cookcli/commit/b0e62ff9bd3f6db8cde7412d0d40763af15becc4))
* **format:** escape user text in markdown output ([#746](https://github.com/cooklang/cookcli/issues/746)) ([ad1cbb3](https://github.com/cooklang/cookcli/commit/ad1cbb3fc7925fdcdf7bbfdc321b865925882fbd))
* **format:** keep multiline metadata inside document comments ([#740](https://github.com/cooklang/cookcli/issues/740)) ([218a5b2](https://github.com/cooklang/cookcli/commit/218a5b27157e9155098378c94beb202e57f76657))
* **format:** re-emit the = scaling lock in cooklang source ([#737](https://github.com/cooklang/cookcli/issues/737)) ([6191ef7](https://github.com/cooklang/cookcli/commit/6191ef7c86df4d4773e1ce1c999c6024b8509cc8))
* **format:** read schema.org durations through cooklang's parser ([#705](https://github.com/cooklang/cookcli/issues/705)) ([#741](https://github.com/cooklang/cookcli/issues/741)) ([6262693](https://github.com/cooklang/cookcli/commit/62626939a4f1f7333f0084e64e19fedd15ec09a7))
* **format:** write exact quantities in cooklang source ([#701](https://github.com/cooklang/cookcli/issues/701)) ([#736](https://github.com/cooklang/cookcli/issues/736)) ([a09f41d](https://github.com/cooklang/cookcli/commit/a09f41da345de9b9936e8f782f2e36be047824b8))
* **import:** escape the scraped title in YAML frontmatter ([#730](https://github.com/cooklang/cookcli/issues/730)) ([892ef64](https://github.com/cooklang/cookcli/commit/892ef64f8b3273b6ed300c5aa566c321da6bc6bb))
* **logout:** remove a corrupt session file instead of keeping it ([#716](https://github.com/cooklang/cookcli/issues/716)) ([#727](https://github.com/cooklang/cookcli/issues/727)) ([f53a4dd](https://github.com/cooklang/cookcli/commit/f53a4dd8fdd42683ad2fad39c43be0da90f9f615))
* **pantry:** quote the item name in load warnings, log them once on the server ([#776](https://github.com/cooklang/cookcli/issues/776)) ([a268a71](https://github.com/cooklang/cookcli/commit/a268a7191beca3f5a8fb2c2a6c8dc5fc051f1255))
* **pantry:** refuse add collisions with a different kind of entry ([#748](https://github.com/cooklang/cookcli/issues/748)) ([b3d738d](https://github.com/cooklang/cookcli/commit/b3d738d63b4790a395f933b0df0eb8093b74695b))
* **pantry:** refuse quantities and dates the file cannot read back ([#753](https://github.com/cooklang/cookcli/issues/753)) ([cc795bd](https://github.com/cooklang/cookcli/commit/cc795bde57cfdaadb0e64169de470af09443f4ff))
* **parser:** strip a UTF-8 BOM before parsing recipes ([#742](https://github.com/cooklang/cookcli/issues/742)) ([c93fd51](https://github.com/cooklang/cookcli/commit/c93fd514d5d8183eb9aafa199eec0bd44d3b879d))
* point out aisle.conf lines written like a # or -- comment ([#688](https://github.com/cooklang/cookcli/issues/688)) ([1c495d2](https://github.com/cooklang/cookcli/commit/1c495d210bb0d55ec043c1e25e0aef99ef6171a8)), closes [#687](https://github.com/cooklang/cookcli/issues/687)
* refuse scales and quantities that cannot round-trip ([#722](https://github.com/cooklang/cookcli/issues/722)) ([#755](https://github.com/cooklang/cookcli/issues/755)) ([7366e50](https://github.com/cooklang/cookcli/commit/7366e50d24dc70e24d67505854bd68ee416634e1))
* **seed:** fail on per-file write errors instead of exiting 0 ([#707](https://github.com/cooklang/cookcli/issues/707)) ([#725](https://github.com/cooklang/cookcli/issues/725)) ([2edb7e8](https://github.com/cooklang/cookcli/commit/2edb7e862d35d304ab45b921512a7e5db8663c3f))
* **seed:** report create_dir_all failure instead of panicking ([#706](https://github.com/cooklang/cookcli/issues/706)) ([#724](https://github.com/cooklang/cookcli/issues/724)) ([32bac24](https://github.com/cooklang/cookcli/commit/32bac24bcfc61029ae787906cf495b8a7d04ae57))
* **server:** hold recipe_image to the recipe-extension rule ([#750](https://github.com/cooklang/cookcli/issues/750)) ([5822cf8](https://github.com/cooklang/cookcli/commit/5822cf8b2e3a2003d0d966ca39d4e3143809459c))
* **server:** keep pantry edits inside /api/pantry ([#666](https://github.com/cooklang/cookcli/issues/666)) ([ad7c9a9](https://github.com/cooklang/cookcli/commit/ad7c9a9da906f64fd3b50e0bbf36da7954d064ae))
* **server:** keep recipe references inside the collection ([#749](https://github.com/cooklang/cookcli/issues/749)) ([42bcbe2](https://github.com/cooklang/cookcli/commit/42bcbe209a5299c6ad864ba0ad7f3cad4f672abf))
* **server:** keep requests inside the collection once links resolve ([#751](https://github.com/cooklang/cookcli/issues/751)) ([7ad607f](https://github.com/cooklang/cookcli/commit/7ad607f6beb4b49b865a05b295cb34488fa7cf92))
* **server:** keep the server's paths out of what it sends ([#670](https://github.com/cooklang/cookcli/issues/670)) ([7341a28](https://github.com/cooklang/cookcli/commit/7341a28d90c2aefdc745fc74c25afff993ba0c78))
* **server:** say on the shopping list when the pantry file could not be used ([#691](https://github.com/cooklang/cookcli/issues/691)) ([73b35fc](https://github.com/cooklang/cookcli/commit/73b35fcaa670bc227dc8283a9f6ea6100fc6d655))
* **server:** say why a change was refused after signing out ([#683](https://github.com/cooklang/cookcli/issues/683)) ([c18ae1a](https://github.com/cooklang/cookcli/commit/c18ae1ae6c83118d578e6d55308cd4eacfff224b)), closes [#675](https://github.com/cooklang/cookcli/issues/675)
* **server:** serve only recipes and pictures from the recipe folder ([#668](https://github.com/cooklang/cookcli/issues/668)) ([0b24597](https://github.com/cooklang/cookcli/commit/0b245975ad9f338c3e4bbfd150c1dfbab3baf450)), closes [#658](https://github.com/cooklang/cookcli/issues/658)
* **shopping-list:** error clearly on a directory without recipes ([#723](https://github.com/cooklang/cookcli/issues/723)) ([#732](https://github.com/cooklang/cookcli/issues/732)) ([5e4e822](https://github.com/cooklang/cookcli/commit/5e4e82260421c750332cd6862071beda1e3efd5a))
* **shopping-list:** list a reference that cannot be scaled instead of failing ([#684](https://github.com/cooklang/cookcli/issues/684)) ([538a85b](https://github.com/cooklang/cookcli/commit/538a85bcb185f43386c51f7d4216640324ffcfdc))
* **shopping-list:** merge case variants into one item ([#694](https://github.com/cooklang/cookcli/issues/694)) ([#747](https://github.com/cooklang/cookcli/issues/747)) ([ab74ace](https://github.com/cooklang/cookcli/commit/ab74acef2cb83783d8b3e27a8ede20f8f9726e07))
* **shopping-list:** refuse -o that would overwrite an input recipe ([#731](https://github.com/cooklang/cookcli/issues/731)) ([9f2aa15](https://github.com/cooklang/cookcli/commit/9f2aa15aa4ee239347288982a25980ea736d523b))
* **shopping-list:** refuse scaling a recipe that makes nothing ([#752](https://github.com/cooklang/cookcli/issues/752)) ([91cd1e4](https://github.com/cooklang/cookcli/commit/91cd1e4ffab77030eb57ef61f6f97bc8536539b8))
* **shopping-list:** scale a reference to half servings without rounding ([#681](https://github.com/cooklang/cookcli/issues/681)) ([4abe520](https://github.com/cooklang/cookcli/commit/4abe520f2fbf5293d555628e2a8b0a1d17a15355)), closes [#680](https://github.com/cooklang/cookcli/issues/680)
* **update:** compare versions semantically, not as strings ([#729](https://github.com/cooklang/cookcli/issues/729)) ([94d7162](https://github.com/cooklang/cookcli/commit/94d7162acea0cb09273e7050bc1e669be2ed2d9d))
* **update:** error cleanly on an unlisted arch or OS ([#720](https://github.com/cooklang/cookcli/issues/720)) ([#728](https://github.com/cooklang/cookcli/issues/728)) ([ea1abf4](https://github.com/cooklang/cookcli/commit/ea1abf4a8bf98661082e87b566b576e7ab5a8995))

## [0.38.1](https://github.com/cooklang/cookcli/compare/v0.38.0...v0.38.1) (2026-10-09)


### Bug Fixes

* **server:** keep the ticks on aisle names when a recipe is removed ([#655](https://github.com/cooklang/cookcli/issues/655)) ([ae06d8f](https://github.com/cooklang/cookcli/commit/ae06d8f636ebfa628bd6769c76bca0ff6ba3276c))
* **server:** name recipes relative to the collection in GET /api/recipes ([#639](https://github.com/cooklang/cookcli/issues/639)) ([457e3f7](https://github.com/cooklang/cookcli/commit/457e3f7c0e59eedee882c54a2be1eb4311b26db1)), closes [#638](https://github.com/cooklang/cookcli/issues/638)
* **server:** remove the shopping list entry that was clicked ([#646](https://github.com/cooklang/cookcli/issues/646)) ([da0da75](https://github.com/cooklang/cookcli/commit/da0da75cd1d592261a181dc3c8d2ce6e56365f92)), closes [#645](https://github.com/cooklang/cookcli/issues/645)
* **server:** show the server's paths on Preferences to admins only ([#642](https://github.com/cooklang/cookcli/issues/642)) ([4983af0](https://github.com/cooklang/cookcli/commit/4983af0ba1fb34a3b1233204498cec8e7fa5e7ee)), closes [#637](https://github.com/cooklang/cookcli/issues/637)
* **web:** keep the shopping list ticks when the aisle picker appears ([#648](https://github.com/cooklang/cookcli/issues/648)) ([811c42f](https://github.com/cooklang/cookcli/commit/811c42ff707ce97b5ab8da52d0cfa61fcf2a9c97)), closes [#647](https://github.com/cooklang/cookcli/issues/647)

## [0.38.0](https://github.com/cooklang/cookcli/compare/v0.37.0...v0.38.0) (2026-10-07)


### Features

* **i18n:** add Italian translation ([61a3a18](https://github.com/cooklang/cookcli/commit/61a3a18ce6f5bfb4ad4feeb046b2f44187fa6cdb))
* **i18n:** add Italian translation ([2493e79](https://github.com/cooklang/cookcli/commit/2493e792d5392ddc177d14e745c3e5a6697caf8c))
* **i18n:** add Japanese translation ([8a14482](https://github.com/cooklang/cookcli/commit/8a14482718bccf84bf70f1f7cb1283fc5eb7cc53))
* **i18n:** translate the step picture strings into Japanese ([abdfbad](https://github.com/cooklang/cookcli/commit/abdfbad479454c0eba9b2c5873d484b95f42414a))
* **packaging:** build .deb packages for Debian and Ubuntu ([#577](https://github.com/cooklang/cookcli/issues/577)) ([7932282](https://github.com/cooklang/cookcli/commit/79322824de48d9de02aac7a9fd8e46febf38c7fd))
* **pantry:** don't count missing optional ingredients ([e5b6272](https://github.com/cooklang/cookcli/commit/e5b6272cd16585e274052189a664df058333209b))
* **pantry:** don't count missing optional ingredients ([584e3e2](https://github.com/cooklang/cookcli/commit/584e3e2068d76a906e0ef954934622950efcf692))
* recognise optional ingredients and cookware (cooklang 0.19) ([993766e](https://github.com/cooklang/cookcli/commit/993766e36c24463082fae757b051b49e094e1813))
* recognise optional ingredients and cookware (cooklang 0.19) ([22ab899](https://github.com/cooklang/cookcli/commit/22ab8997cff4c6ecfaa96818f9bae652f40446ae))
* **server:** --recipes-only shows guests only the recipes ([#621](https://github.com/cooklang/cookcli/issues/621)) ([d682b15](https://github.com/cooklang/cookcli/commit/d682b15d1b6aa79bbda315ac15942fbab9c086d8))
* **server:** opt-in sign-in before anything can be changed ([#534](https://github.com/cooklang/cookcli/issues/534)) ([0e8dacf](https://github.com/cooklang/cookcli/commit/0e8dacff35ccdc8f9f01cf649062130a241ff1b6))
* **server:** pages to manage aisles ([#631](https://github.com/cooklang/cookcli/issues/631)) ([637cc4d](https://github.com/cooklang/cookcli/commit/637cc4d4ec2e6be1a37823dc382c0f351ce332e4))
* **server:** read --cors-origin from COOK_CORS_ORIGIN ([dc23f37](https://github.com/cooklang/cookcli/commit/dc23f37ac242164b1b3d3026da98456d184f51b4))
* **server:** reader / shopper / editor / admin roles for signed-in users ([#563](https://github.com/cooklang/cookcli/issues/563)) ([2c82f28](https://github.com/cooklang/cookcli/commit/2c82f28c43e0442a9cd00eec44ac60c9a8c9ccd8))
* **server:** rename a recipe or menu from the editor ([#623](https://github.com/cooklang/cookcli/issues/623)) ([2c6e839](https://github.com/cooklang/cookcli/commit/2c6e8395a1e00be0cd28da333cd7b8de05cecd11))
* **server:** upload step pictures from the web editor ([#584](https://github.com/cooklang/cookcli/issues/584)) ([745b349](https://github.com/cooklang/cookcli/commit/745b34924ce690ecdc7d27b1451676623b9ad6bc)), closes [#562](https://github.com/cooklang/cookcli/issues/562)
* **shopping-list:** leave optional ingredients out unless --include-optional ([e389b43](https://github.com/cooklang/cookcli/commit/e389b4345fe9a9ffd018d3a9badd84eacb0f73b7))
* **shopping-list:** leave optional ingredients out unless --include-optional ([fa72db6](https://github.com/cooklang/cookcli/commit/fa72db6854c8e31a7ac1f0d6d7362f246c076062))
* **ui:** change a meal plan from its calendar ([#610](https://github.com/cooklang/cookcli/issues/610)) ([0734d32](https://github.com/cooklang/cookcli/commit/0734d3210662dba469d36e4632b6f52a84432a94))
* **ui:** Cooklang toolbar above the recipe editor ([#540](https://github.com/cooklang/cookcli/issues/540)) ([b6f77c9](https://github.com/cooklang/cookcli/commit/b6f77c962bc9106d90e92984dbc697c38df63f42))
* **ui:** create and edit menus with a recipe picker ([#558](https://github.com/cooklang/cookcli/issues/558)) ([8acfd64](https://github.com/cooklang/cookcli/commit/8acfd648db7dd066a9c24a041838e2c2034b8d13))
* **ui:** meal plans laid out as a calendar ([#596](https://github.com/cooklang/cookcli/issues/596)) ([27006e1](https://github.com/cooklang/cookcli/commit/27006e1d2cc19adbc3ee99113836f507a7cd59cd))
* **ui:** open a menu's recipes at the scale the menu asks for ([#561](https://github.com/cooklang/cookcli/issues/561)) ([4c46135](https://github.com/cooklang/cookcli/commit/4c4613553eb027b0a15b982ed5bfb13e63c9709e))
* **ui:** random recipe button scoped to the current folder ([#554](https://github.com/cooklang/cookcli/issues/554)) ([73b095b](https://github.com/cooklang/cookcli/commit/73b095b0ac5a305e43d46c10412a2fa201cb924b)), closes [#544](https://github.com/cooklang/cookcli/issues/544)
* **ui:** scale a recipe by servings when it declares them ([#565](https://github.com/cooklang/cookcli/issues/565)) ([1e2978f](https://github.com/cooklang/cookcli/commit/1e2978f8c1ca618634dbc80cbba84917cdb26b07))
* **web:** shrink title pictures in the browser, always re-encode on the server ([5d70e2e](https://github.com/cooklang/cookcli/commit/5d70e2e5d4f9b64133a1bdc98b72fde2b46bb887))


### Bug Fixes

* **build:** leave the output dir out of the listing pages ([#634](https://github.com/cooklang/cookcli/issues/634)) ([d324d5c](https://github.com/cooklang/cookcli/commit/d324d5c1cac5d1fe3ededb98354af11d868abfe1)), closes [#632](https://github.com/cooklang/cookcli/issues/632)
* **ci:** stop CI and releases from failing silently ([#569](https://github.com/cooklang/cookcli/issues/569)) ([d7ddece](https://github.com/cooklang/cookcli/commit/d7ddecef89215e6ae770cfdec76d00e448056a75))
* **deps:** bump rustls to 0.23.45 (GHSA-2mjx-qc3c-rqvc) ([#641](https://github.com/cooklang/cookcli/issues/641)) ([1bbbc73](https://github.com/cooklang/cookcli/commit/1bbbc73a1fbb9af3a4c0529ee2b6da2467fff736)), closes [#640](https://github.com/cooklang/cookcli/issues/640)
* **i18n:** drop the error page strings defined twice ([#579](https://github.com/cooklang/cookcli/issues/579)) ([9e0fd06](https://github.com/cooklang/cookcli/commit/9e0fd06495a8c034a5b923801eb70f9c15ccbdf7))
* **i18n:** translate the messages that only existed in English ([#567](https://github.com/cooklang/cookcli/issues/567)) ([347e0e2](https://github.com/cooklang/cookcli/commit/347e0e262f5fa510594098ffc55effdb995ab711))
* **pantry:** don't wrap "optional" in a second pair of parentheses ([#627](https://github.com/cooklang/cookcli/issues/627)) ([6b9cff2](https://github.com/cooklang/cookcli/commit/6b9cff27375cd777fe5bb1957c424712ecb38ef8)), closes [#626](https://github.com/cooklang/cookcli/issues/626)
* report non-numeric timer values in doctor ([#614](https://github.com/cooklang/cookcli/issues/614)) ([270c7e6](https://github.com/cooklang/cookcli/commit/270c7e65be63005321fe9c614709bf99d86b5edf))
* **server:** keep search and menu on one line on mobile ([7cc2c4a](https://github.com/cooklang/cookcli/commit/7cc2c4a03285bcd077664d27b090b2f34d479de9))
* **server:** limit the recipe file endpoints to .cook and .menu files ([#550](https://github.com/cooklang/cookcli/issues/550)) ([6ff6f9c](https://github.com/cooklang/cookcli/commit/6ff6f9c011c998005719fc79f7991f126c7e3a06)), closes [#545](https://github.com/cooklang/cookcli/issues/545)
* **server:** name shopping list entries by their recipe title ([#625](https://github.com/cooklang/cookcli/issues/625)) ([5db3066](https://github.com/cooklang/cookcli/commit/5db3066a64cb345000c0d36910ef06205121dbe9))
* **server:** never delete a folder when refusing a new recipe path ([#582](https://github.com/cooklang/cookcli/issues/582)) ([2b2b075](https://github.com/cooklang/cookcli/commit/2b2b0751b553c07da91d72381ec52c3690e06edd)), closes [#549](https://github.com/cooklang/cookcli/issues/549)
* **server:** refuse cross-site WebSocket connections to the language server ([#524](https://github.com/cooklang/cookcli/issues/524)) ([c3c1b9e](https://github.com/cooklang/cookcli/commit/c3c1b9ebd9efdd5eedf8939957ec719deffe7515))
* **server:** same-origin by default, and refuse unknown Host names ([#583](https://github.com/cooklang/cookcli/issues/583)) ([0ef9105](https://github.com/cooklang/cookcli/commit/0ef91059dbf9d6be6b03194640aee95a70e58678)), closes [#546](https://github.com/cooklang/cookcli/issues/546)
* **server:** trust only localhost and IP addresses as the server's own origin ([d9eb064](https://github.com/cooklang/cookcli/commit/d9eb0640c08867f9a4f4369cbb17aa582079435d))
* stop listing macOS ._ files as recipes ([#557](https://github.com/cooklang/cookcli/issues/557)) ([87c4f7b](https://github.com/cooklang/cookcli/commit/87c4f7bb27b3f08cb33dc0d855c7b73748943af0)), closes [#555](https://github.com/cooklang/cookcli/issues/555)
* trim spaces around names typed for new files, pantry items and checks ([#616](https://github.com/cooklang/cookcli/issues/616)) ([d51584d](https://github.com/cooklang/cookcli/commit/d51584d5e197f17b0e32101baeb3be16103dc6cb))
* **ui:** make Done the main action once a title picture is set ([#588](https://github.com/cooklang/cookcli/issues/588)) ([efea22d](https://github.com/cooklang/cookcli/commit/efea22daa8e7801627bd7a570ebeb3db2ecde79b)), closes [#587](https://github.com/cooklang/cookcli/issues/587)
* **web:** stop step picture paths escaping cooking mode's img src ([f4cf875](https://github.com/cooklang/cookcli/commit/f4cf8754822b010e1ca9ca0e2b2630cf95a1cdfd))
* **web:** stop step picture paths escaping cooking mode's img src ([73ac842](https://github.com/cooklang/cookcli/commit/73ac8422b54484bc000dc03212402dcb619e14b6)), closes [#548](https://github.com/cooklang/cookcli/issues/548)

## [0.37.0](https://github.com/cooklang/cookcli/compare/v0.36.0...v0.37.0) (2026-09-24)


### Features

* **build:** generate Atom and RSS feeds with --feed ([f612a38](https://github.com/cooklang/cookcli/commit/f612a3856c5b1deefe1100770ad9310e6863af0f)), closes [#503](https://github.com/cooklang/cookcli/issues/503)
* **build:** let --feed reuse the --sitemap URL ([4fcb1ed](https://github.com/cooklang/cookcli/commit/4fcb1edc9f49ddbe8391320d3b7113f2001496df))
* **cooking-mode:** add interactive countdown timers ([4e15c36](https://github.com/cooklang/cookcli/commit/4e15c36a7d6c17238ee9ec3d10e359c9b70066da))
* **server:** render URL metadata values as clickable links ([20950f7](https://github.com/cooklang/cookcli/commit/20950f745f0f8aef29b352fa168509b7484a5034))
* **server:** render URL metadata values as clickable links ([e3e7c7e](https://github.com/cooklang/cookcli/commit/e3e7c7eb05bf9144c1ec3514908c8618a0b255f1))
* **server:** serve Atom and RSS feeds at /atom.xml and /rss.xml ([353941f](https://github.com/cooklang/cookcli/commit/353941fbab8e7fc8f5cbac61c61203b7ef9dc8fc))


### Bug Fixes

* **core:** honour COOK_CONFIG_DIR so tests cannot reach a real session ([be252dc](https://github.com/cooklang/cookcli/commit/be252dc5e5d6197112137bb3edd87201ceb18c01))
* **core:** honour COOK_CONFIG_DIR so tests cannot reach a real session ([ea19b1a](https://github.com/cooklang/cookcli/commit/ea19b1a54ae02b5906f124ce559f8ff0003fc470))
* **docker:** embed the lsp feature so the web editor works ([eb0bfc8](https://github.com/cooklang/cookcli/commit/eb0bfc8c8b13c13bddddf1fcb0d817d5a0ae036e))
* **docker:** embed the lsp feature so the web editor works ([63a54d6](https://github.com/cooklang/cookcli/commit/63a54d60f296ab39ee3920d258165802a5371d39))
* **server:** cap concurrent LSP sessions ([3a31c01](https://github.com/cooklang/cookcli/commit/3a31c0128baa841357a82f188ef89dcc6a0b5999))
* **server:** cap concurrent LSP sessions ([f2cafac](https://github.com/cooklang/cookcli/commit/f2cafac3bdb571a833d981d2c9892f4bb074869a))
* **server:** don't announce reads of the shopping list as changes ([3f8b445](https://github.com/cooklang/cookcli/commit/3f8b44537f565ecec4c30a8f1572d0d094f8b4c2))
* **server:** keep /recipe and /directory inside the recipe directory ([9652975](https://github.com/cooklang/cookcli/commit/9652975489211368361b3e701a95c2735e1b76fd))
* **server:** keep request-supplied paths inside the recipe directory ([b32e76e](https://github.com/cooklang/cookcli/commit/b32e76e00703c7c3d5200ab6a779f03b51414ce2))
* **server:** keep the shopping list inside the recipe directory ([c81609e](https://github.com/cooklang/cookcli/commit/c81609eb8c6433041adbd497a5cff82224278f49))
* **server:** tell a lagging SSE subscriber the whole list changed ([227873f](https://github.com/cooklang/cookcli/commit/227873fc47ac4bcdd355283bdcb87d6dcc8e5713))
* **web:** leave re-reading the ticks to the tick's own announcement ([3e17fb5](https://github.com/cooklang/cookcli/commit/3e17fb5194edee07af152ee3a6aad3af0cf915fb))
* **web:** make the editor diagnostic popup readable in dark mode ([331696c](https://github.com/cooklang/cookcli/commit/331696caa66d8286f94198bffaa12ac7d90228a5))
* **web:** make the editor diagnostic popup readable in dark mode ([f4e86cb](https://github.com/cooklang/cookcli/commit/f4e86cb4da0e536236e40cd1f2577fc31cd1ef25))
* **web:** only re-render the shopping list where it changed ([f3e1181](https://github.com/cooklang/cookcli/commit/f3e11813e145c58c1bd54bb67cc1a5f424982dbd))

## [0.36.0](https://github.com/cooklang/cookcli/compare/v0.35.0...v0.36.0) (2026-09-18)


### Features

* **cli:** add `cook completions <shell>` for shell completion scripts ([56c5376](https://github.com/cooklang/cookcli/commit/56c5376a9cba5c57600147c5efd0e4858f990a7c))
* **cli:** add `cook completions <shell>` for shell completion scripts ([a1fc3f0](https://github.com/cooklang/cookcli/commit/a1fc3f0244998031ee30e009958bfa6da77c0668)), closes [#467](https://github.com/cooklang/cookcli/issues/467)
* **doctor:** show which recipes use each reported ingredient ([dca25c1](https://github.com/cooklang/cookcli/commit/dca25c18929a2ec8f40aa3ecbc84dc582938c183))
* **doctor:** show which recipes use each reported ingredient ([35471a3](https://github.com/cooklang/cookcli/commit/35471a3e9e0a2d2934dd93b8cfbb58922e1b8566)), closes [#485](https://github.com/cooklang/cookcli/issues/485)
* **packaging:** add Fedora RPM packaging ([97447ab](https://github.com/cooklang/cookcli/commit/97447ab1fb4cfe2145236e93c1ba7feefbd5ea58))
* **server:** add --cors-origin and --cors-allow-credentials ([979addf](https://github.com/cooklang/cookcli/commit/979addfbeae20fed4d3bcbb948a485535b995a32)), closes [#465](https://github.com/cooklang/cookcli/issues/465)
* **server:** build the CORS layer from the validated config ([26f7bf0](https://github.com/cooklang/cookcli/commit/26f7bf086a860fe1a202b037377edccdf17ac2ba))
* **server:** make CORS configuration configurable ([282eaaa](https://github.com/cooklang/cookcli/commit/282eaaa2b909ac43b50b5e27adef0237887763ee))
* **server:** refuse cross-origin writes under the wildcard default ([d314e78](https://github.com/cooklang/cookcli/commit/d314e780bac2394b03d63e8773866d3ab8131b1c))
* **server:** validate CORS origin and credential flags ([85d3f95](https://github.com/cooklang/cookcli/commit/85d3f95ff48f60496703b4142a65953d61adbb06))
* **ui:** add token layer and component vocabulary ([2901588](https://github.com/cooklang/cookcli/commit/2901588222886af60851fff0e1575bc3d3999893))
* **ui:** token foundation and Cooklang palette, existing layout kept ([a83a5a8](https://github.com/cooklang/cookcli/commit/a83a5a85a8c541b0c5a3884b97a0b5758db3a7ab))


### Bug Fixes

* **build:** emit search index as a script so file:// search works ([0234e89](https://github.com/cooklang/cookcli/commit/0234e8954cb511acaad50fc8a7ba55b12013efb5))
* **build:** emit search index as a script so file:// search works ([792338f](https://github.com/cooklang/cookcli/commit/792338fc3bd42248ab1695448f5d9c022e2ff6ae)), closes [#471](https://github.com/cooklang/cookcli/issues/471)
* **build:** harden search index load and scope the file:// claim ([091a916](https://github.com/cooklang/cookcli/commit/091a916af85f40161a8ac0ec9f086a7854d7b024))
* **build:** ship only compiled stylesheets and scripts in the static site ([b28ba40](https://github.com/cooklang/cookcli/commit/b28ba40c777cf4e67b06c3ad01d0e76ace04318d)), closes [#493](https://github.com/cooklang/cookcli/issues/493)
* **build:** wire resolved --lang to &lt;html lang&gt; attribute ([1c13d44](https://github.com/cooklang/cookcli/commit/1c13d447b048d631aa2ff827bc96633de063542b)), closes [#470](https://github.com/cooklang/cookcli/issues/470)
* **doctor:** compare reported recipe paths without assuming a separator ([1abbab4](https://github.com/cooklang/cookcli/commit/1abbab41fa93ed824d93c333ef91ba56952924f3))
* **editor:** do not show Saved before any save ([cb93179](https://github.com/cooklang/cookcli/commit/cb93179406db430531e23c8594ca2515c5390df0)), closes [#491](https://github.com/cooklang/cookcli/issues/491)
* **editor:** syntax colours from tokens instead of hex ([cb4f830](https://github.com/cooklang/cookcli/commit/cb4f830c6cb16ebbc0fb10717444a0c81b659017)), closes [#490](https://github.com/cooklang/cookcli/issues/490)
* **format:** stop hard wrapping markdown output ([831eec8](https://github.com/cooklang/cookcli/commit/831eec88433d099fd0b7fe905dd0d262595f4a74))
* **format:** stop hard wrapping markdown output ([b86976c](https://github.com/cooklang/cookcli/commit/b86976c684503943ee0f42cfef7eaea1d1d035ba)), closes [#497](https://github.com/cooklang/cookcli/issues/497)
* **i18n:** translate icon-button labels ([d874c04](https://github.com/cooklang/cookcli/commit/d874c04dd018b19b11e31cea0075308feb88f084)), closes [#488](https://github.com/cooklang/cookcli/issues/488)
* **packaging:** attach the built RPMs to the release ([d70964f](https://github.com/cooklang/cookcli/commit/d70964fdbdc3a042f8bb2419d9ccc1e237c1abef))
* **packaging:** give the build root the toolchain the spec asks for ([c52da27](https://github.com/cooklang/cookcli/commit/c52da27dd67f045e6a802d3fb06b1bcb3fdd896f))
* **packaging:** keep the packaged binary stripped ([253bf34](https://github.com/cooklang/cookcli/commit/253bf34f051e21b96adf2698384efdd5a49c1629))
* **packaging:** make the RPM workflow build again ([641f530](https://github.com/cooklang/cookcli/commit/641f530f18f97c8426a22306a96d632a42886eaa))
* **search:** decode recipe files lossily instead of failing on invalid UTF-8 ([ae3b33e](https://github.com/cooklang/cookcli/commit/ae3b33ea4c52c1a0f98348d593f8b76873c66943))
* **search:** decode recipe files lossily instead of failing on invalid UTF-8 ([3c8072a](https://github.com/cooklang/cookcli/commit/3c8072aac28139d60cfd95e595f46b86e803ac4a))
* **search:** pick up cooklang-find 0.7.1 for invalid UTF-8 in front matter ([2f0de89](https://github.com/cooklang/cookcli/commit/2f0de89748b8b4e13151af9a6d174d0d9d41678d)), closes [#498](https://github.com/cooklang/cookcli/issues/498)
* **server:** accept bracketed IPv6 CORS origins ([8172463](https://github.com/cooklang/cookcli/commit/8172463d8cf1cb86d8b5e27f0d91ea7f1f18492c))
* **server:** read the write guard's host from the Host header only ([abe2976](https://github.com/cooklang/cookcli/commit/abe2976f63e6f89fafb1716c88909b90a1e1431f))
* **server:** reject CORS origins that could never match ([0e76be4](https://github.com/cooklang/cookcli/commit/0e76be4bb68878b06af12fb48e723f23b695a5e9))
* **server:** reject CORS origins with an empty host ([b32ac93](https://github.com/cooklang/cookcli/commit/b32ac93d0fa1e0b331b420f9672323c725873f69))
* **server:** report `tags` as an array whatever the frontmatter spelled ([cab61d8](https://github.com/cooklang/cookcli/commit/cab61d828a5f6c0831d4fc31e750ff3c538be662))
* **server:** report `tags` as an array whatever the frontmatter spelled ([fc2c8a1](https://github.com/cooklang/cookcli/commit/fc2c8a1f5e5bcd2746d9da95175a5da858b9c374))
* **server:** stop deriving the new-recipe host from a forgeable header ([ea9138b](https://github.com/cooklang/cookcli/commit/ea9138be2f3e8524eaaa9474976e24e15d767532))
* **server:** take the API docs host from Host, not X-Forwarded-Host ([76826a8](https://github.com/cooklang/cookcli/commit/76826a87f9596b7e4d303c1f6f1191ddfa604276))
* **server:** take the API docs host from Host, not X-Forwarded-Host ([57b0e3d](https://github.com/cooklang/cookcli/commit/57b0e3d1d68b3b40589ff89ee0a8731950f26809))
* **shopping-list:** cap reference depth, and cover the yield branch ([c73c1da](https://github.com/cooklang/cookcli/commit/c73c1da4f7351bfb9a4ec9c2296c47d0c96ab4f4))
* **shopping-list:** follow recipe references all the way down ([6034ee1](https://github.com/cooklang/cookcli/commit/6034ee1b04a68573f1559b8e5f5543f15634b5d9))
* **shopping-list:** follow recipe references all the way down ([a69b461](https://github.com/cooklang/cookcli/commit/a69b4619cc47a5d530b501575779945184f33df8)), closes [#509](https://github.com/cooklang/cookcli/issues/509)
* **ui:** build the scale URL safely and guard bad scale values ([108359b](https://github.com/cooklang/cookcli/commit/108359b4436d7d33c89243b6d8a10ca4c181fda0))
* **ui:** keep icon-only actions below lg, tidy print rules and docs ([c5aa9c2](https://github.com/cooklang/cookcli/commit/c5aa9c255353b06fe91176c7c14d2d0a0b210af5))
* **ui:** keep overflow menu highlight and brand mark legible ([efb561d](https://github.com/cooklang/cookcli/commit/efb561d7702990632a36845f3f9acd2d2baee58a))
* **ui:** pantry stock colour, compact inline buttons, smaller row icons ([3ca61d1](https://github.com/cooklang/cookcli/commit/3ca61d1a96dc2539d930db05be3c2a185ecf34e8))
* **ui:** recipes index review fixes ([af83ef6](https://github.com/cooklang/cookcli/commit/af83ef66e33972b3c00402f0ebbc05661a2e6225))
* **ui:** safe scale navigation on menus, aria-pressed on preference toggles ([944972c](https://github.com/cooklang/cookcli/commit/944972c1f18ca1bf77b4f3a8f1ca66137bd888cb))
* **ui:** show the new-recipe error border, ring its input, compact API chips ([1d310a4](https://github.com/cooklang/cookcli/commit/1d310a4aed37a239e1e41d5d8abc3ae70cfb21ee))
* **ui:** tighten token foundation after review ([b1b64df](https://github.com/cooklang/cookcli/commit/b1b64df58413726d8bea05f96545f12f03fbe951))
* **ui:** white text on filled buttons via a darker accent fill ([16293bb](https://github.com/cooklang/cookcli/commit/16293bbf989900484a7001b44b5b867b0bcd3901))
* **web:** align the pantry page with the header width ([f0f7c24](https://github.com/cooklang/cookcli/commit/f0f7c243a4c4e5fab8555cc561cc2611394209c1))
* **web:** close the UI follow-ups from [#456](https://github.com/cooklang/cookcli/issues/456) ([9b19857](https://github.com/cooklang/cookcli/commit/9b19857fa3518a49e53bb3eb0423d4dd80aec065))
* **web:** escape recipe names in server-mode search results ([1b578c9](https://github.com/cooklang/cookcli/commit/1b578c928c4c688f1473dccd6b2d66b21ab778de)), closes [#487](https://github.com/cooklang/cookcli/issues/487)
* **web:** keep the served order on the default sort ([8f4f144](https://github.com/cooklang/cookcli/commit/8f4f144409aad07ffd2eb5b71714b45a4c12f60c)), closes [#486](https://github.com/cooklang/cookcli/issues/486)
* **web:** no skipped heading levels on API docs and sectioned recipes ([227d09e](https://github.com/cooklang/cookcli/commit/227d09e6a62ee69616fcfb16160d01825dde216c)), closes [#492](https://github.com/cooklang/cookcli/issues/492)
* **web:** show the shopping list empty state after clearing ([89c0696](https://github.com/cooklang/cookcli/commit/89c0696f59683326b5ef7841bc78be73ef6613e5)), closes [#489](https://github.com/cooklang/cookcli/issues/489)
* **web:** sort the recipes index naturally on the server ([feaedb4](https://github.com/cooklang/cookcli/commit/feaedb4e15291f363badb1522a0cb4a7b2a6da1d)), closes [#486](https://github.com/cooklang/cookcli/issues/486)

## [0.35.0](https://github.com/cooklang/cookcli/compare/v0.34.0...v0.35.0) (2026-08-30)


### Features

* add the --no-cors argument to bypass cors verification ([47a21dc](https://github.com/cooklang/cookcli/commit/47a21dc19c530ce5e90183baf704e22237312275))
* add the --no-cors argument to bypass cors verification ([1c60836](https://github.com/cooklang/cookcli/commit/1c60836fcf4fcae226e5aee6216d0be7e64f9de8))


### Bug Fixes

* formating ([dfec70f](https://github.com/cooklang/cookcli/commit/dfec70f7af4d77c3d11c79ff8b4fe22dadf3f16d))

## [0.34.0](https://github.com/cooklang/cookcli/compare/v0.33.1...v0.34.0) (2026-08-23)


### Features

* **core:** extract command logic into a cookcli-core library crate ([7273ce1](https://github.com/cooklang/cookcli/commit/7273ce1f1eede92f110ffb174658b7e178d56932))
* **core:** let a shopping list be built from in-memory recipe text ([9a1548a](https://github.com/cooklang/cookcli/commit/9a1548aea9ab17a9cc1e4163b96b575ff5ae0491))
* **format:** publish the recipe converters as cooklang-format ([fc80939](https://github.com/cooklang/cookcli/commit/fc809391dc6c48b84d860569c5737b8a2a9c831c))
* **release:** publish a source tarball with the compiled assets ([#454](https://github.com/cooklang/cookcli/issues/454)) ([09be8d3](https://github.com/cooklang/cookcli/commit/09be8d3d61b3457dbc71c83a6fb0c8359f5e5b27))
* **search:** require every term to match ([ade5e0a](https://github.com/cooklang/cookcli/commit/ade5e0a466191364c921c4112727e8c6c53a18d0)), closes [#425](https://github.com/cooklang/cookcli/issues/425)
* **shopping-list:** add --extra for items no recipe calls for ([#457](https://github.com/cooklang/cookcli/issues/457)) ([edab519](https://github.com/cooklang/cookcli/commit/edab519f69ca154dd5ee081de1973cffd36d2998)), closes [#175](https://github.com/cooklang/cookcli/issues/175)


### Bug Fixes

* build recipe reference paths with '/' on every platform ([caad01a](https://github.com/cooklang/cookcli/commit/caad01a6c5749051fe22562346bd38f83f355c2d)), closes [#442](https://github.com/cooklang/cookcli/issues/442)
* **ci:** skip the Claude review when its token is unavailable ([#455](https://github.com/cooklang/cookcli/issues/455)) ([def1aae](https://github.com/cooklang/cookcli/commit/def1aaee0d5cbaf764d3697a01e3375676340352))
* **ci:** tolerate CRLF checkouts in the api docs freshness test ([#439](https://github.com/cooklang/cookcli/issues/439)) ([1fec807](https://github.com/cooklang/cookcli/commit/1fec8070acb2b0617a230fe1243ec7bf7dcc2631))
* clear the help-wanted backlog ([04c969c](https://github.com/cooklang/cookcli/commit/04c969cba859531082990e74e575be3ecb6b22d5))
* disable bundled_units so quantities keep their authored units ([#433](https://github.com/cooklang/cookcli/issues/433)) ([af80644](https://github.com/cooklang/cookcli/commit/af80644bbb09b94fe2487407434920af810a0993))
* **doctor:** attribute a broken reference to the recipe that wrote it ([8ecbf68](https://github.com/cooklang/cookcli/commit/8ecbf689f4c1a8faa8796f6afcfbdc5bdbcf6fed)), closes [#437](https://github.com/cooklang/cookcli/issues/437)
* **pantry:** edit pantry.conf in place instead of rewriting it ([a2e32fe](https://github.com/cooklang/cookcli/commit/a2e32fe129ee5110f11283359061bd6d5e887168)), closes [#429](https://github.com/cooklang/cookcli/issues/429)
* **recipe:** keep the cooklang formatter idempotent ([a2bdf28](https://github.com/cooklang/cookcli/commit/a2bdf286a8de0ac159bf1c664fe5b556df335b38)), closes [#414](https://github.com/cooklang/cookcli/issues/414)
* **recipe:** order cookware amounts deterministically too ([a84bfa8](https://github.com/cooklang/cookcli/commit/a84bfa866d7b3e84b6dfba2457782029354e7c00))
* **report:** resolve the recipe argument like every other command ([3ffb014](https://github.com/cooklang/cookcli/commit/3ffb014fe44b411b468fcb3bb316aeda630d9e61)), closes [#430](https://github.com/cooklang/cookcli/issues/430)
* **server:** order shopping list quantity components deterministically ([007ea19](https://github.com/cooklang/cookcli/commit/007ea194be23b9ea12a1fb95d99919a81dc6cdf3)), closes [#441](https://github.com/cooklang/cookcli/issues/441)
* **server:** saturate the pantry expiring threshold instead of panicking ([fd36745](https://github.com/cooklang/cookcli/commit/fd3674542011ca86d4bb16c68c5a526ecb137a1a)), closes [#428](https://github.com/cooklang/cookcli/issues/428)
* **shopping-list:** honour --plain in the YAML writer ([08f40cb](https://github.com/cooklang/cookcli/commit/08f40cbaaa10b03daab2cf191305208d1e89cc15)), closes [#419](https://github.com/cooklang/cookcli/issues/419)
* **shopping-list:** order quantity components deterministically ([8c180df](https://github.com/cooklang/cookcli/commit/8c180df2bdadf484dd58445e36c4e8876b3cbd61))
* **shopping-list:** stop expanding a reference that leads back on itself ([4170911](https://github.com/cooklang/cookcli/commit/417091184ddfc5b75b3f50101affda6cf18d82de)), closes [#424](https://github.com/cooklang/cookcli/issues/424)

## [0.33.1](https://github.com/cooklang/cookcli/compare/v0.33.0...v0.33.1) (2026-08-12)


### Bug Fixes

* **ci:** build Linux glibc binary against an older glibc ([#426](https://github.com/cooklang/cookcli/issues/426)) ([7f01da2](https://github.com/cooklang/cookcli/commit/7f01da24e1180806e0720f56b59193c2a255af12)), closes [#420](https://github.com/cooklang/cookcli/issues/420)
* **docker:** add server feature for docker image ([#422](https://github.com/cooklang/cookcli/issues/422)) ([0aa7263](https://github.com/cooklang/cookcli/commit/0aa7263e6dfca1039d4fcd3cf4ff8ab61aac6ab7))

## [0.33.0](https://github.com/cooklang/cookcli/compare/v0.32.1...v0.33.0) (2026-08-10)


### Features

* **build:** add --compress flag to write gzip copies of generated assets ([#389](https://github.com/cooklang/cookcli/issues/389)) ([67e324c](https://github.com/cooklang/cookcli/commit/67e324ca22303b48acf4a6304890d3914b885e70)), closes [#345](https://github.com/cooklang/cookcli/issues/345)
* **build:** add --repo-url flag to link the source repo from the site footer ([#383](https://github.com/cooklang/cookcli/issues/383)) ([8b0121f](https://github.com/cooklang/cookcli/commit/8b0121f45b0b9ee0caee358f23541230d345e96e)), closes [#376](https://github.com/cooklang/cookcli/issues/376)
* **build:** default site language to the system locale and document --lang ([#387](https://github.com/cooklang/cookcli/issues/387)) ([6360bd5](https://github.com/cooklang/cookcli/commit/6360bd53eb9c1c90d2edf1cde943c0efd057bcd8))
* **i18n:** allow pluralization ([#377](https://github.com/cooklang/cookcli/issues/377)) ([3d5be1a](https://github.com/cooklang/cookcli/commit/3d5be1aa5121f45d8acf0511d8baaf172fad21a3))
* put server, import and lsp behind cargo features ([#369](https://github.com/cooklang/cookcli/issues/369)) ([baee2a8](https://github.com/cooklang/cookcli/commit/baee2a8fa5b750332f414a8102dd7e0acbb98b2b)), closes [#366](https://github.com/cooklang/cookcli/issues/366)
* **recipe:** add --paper-size and --margin flags for LaTeX/Typst output ([#382](https://github.com/cooklang/cookcli/issues/382)) ([b78fbd5](https://github.com/cooklang/cookcli/commit/b78fbd5a23c849138b4c81408708a47f095f67e4)), closes [#379](https://github.com/cooklang/cookcli/issues/379)
* **server:** add a button to copy the shopping list as plain text ([#411](https://github.com/cooklang/cookcli/issues/411)) ([08170d5](https://github.com/cooklang/cookcli/commit/08170d5d1aef061ee663ada1db937f3582d012fd)), closes [#380](https://github.com/cooklang/cookcli/issues/380)
* **server:** add API documentation page at /api-docs ([#412](https://github.com/cooklang/cookcli/issues/412)) ([a94c6e2](https://github.com/cooklang/cookcli/commit/a94c6e23240998ed4c54fc6218c23d891efa5b18))
* **server:** add copy options to the shopping list copy button ([#413](https://github.com/cooklang/cookcli/issues/413)) ([0c3feb3](https://github.com/cooklang/cookcli/commit/0c3feb3314e0d7add8ffbea3dabfded2ed671b2c))
* **server:** respect prefers-color-scheme for selecting theme ([#364](https://github.com/cooklang/cookcli/issues/364)) ([cf94de9](https://github.com/cooklang/cookcli/commit/cf94de9bb8ece158594da33d5d7d759d483f4648))


### Bug Fixes

* **deps:** declare cooklang's bundled_units feature explicitly ([#371](https://github.com/cooklang/cookcli/issues/371)) ([cb00cc9](https://github.com/cooklang/cookcli/commit/cb00cc97cb5ea96842e4cace5101a648936c5202)), closes [#366](https://github.com/cooklang/cookcli/issues/366)
* fail the build with instructions when compiled front-end assets are missing ([#404](https://github.com/cooklang/cookcli/issues/404)) ([664db46](https://github.com/cooklang/cookcli/commit/664db4647abf53af24c87fd54e11ab546ed974e2)), closes [#233](https://github.com/cooklang/cookcli/issues/233)
* **i18n:** remove hardcoded english meta titles ([#378](https://github.com/cooklang/cookcli/issues/378)) ([0d2140d](https://github.com/cooklang/cookcli/commit/0d2140d71a325022627de30b9ea7c629ba3fd549))
* satisfy clippy::useless_borrows_in_formatting ([#370](https://github.com/cooklang/cookcli/issues/370)) ([6120c7c](https://github.com/cooklang/cookcli/commit/6120c7c80475c3269aa4713990887f588828dc72))
* **server:** resolve section-style step image names (Recipe.S.N.ext) ([#388](https://github.com/cooklang/cookcli/issues/388)) ([62cc0d6](https://github.com/cooklang/cookcli/commit/62cc0d673d0ec7c2eea826e51c1c9fd1e5333253)), closes [#374](https://github.com/cooklang/cookcli/issues/374)
* **server:** wrap long ingredient notes instead of clipping them ([#386](https://github.com/cooklang/cookcli/issues/386)) ([b34bd12](https://github.com/cooklang/cookcli/commit/b34bd12885954f1a85655eff64c737514fa768d8))

## [0.32.1](https://github.com/cooklang/cookcli/compare/v0.32.0...v0.32.1) (2026-06-26)


### Miscellaneous Chores

* release 0.32.1 ([bb6471f](https://github.com/cooklang/cookcli/commit/bb6471f0f845db2bf9f378ccf5e294937e47b4bc))

## [0.32.0](https://github.com/cooklang/cookcli/compare/v0.31.0...v0.32.0) (2026-06-12)


### Features

* add recipe sorting by name, modified date, and created date ([#356](https://github.com/cooklang/cookcli/issues/356)) ([633de0b](https://github.com/cooklang/cookcli/commit/633de0bbcb85dca2c0e97b6fce7d23624fd7eccf))
* make shopping list and pantry nav links configurable via settings ([#357](https://github.com/cooklang/cookcli/issues/357)) ([e6bd4ca](https://github.com/cooklang/cookcli/commit/e6bd4ca528c9955a82b438cd83123a7f21af1efc))

## [0.31.0](https://github.com/cooklang/cookcli/compare/v0.30.0...v0.31.0) (2026-06-09)


### Features

* **build:** generate sitemap.xml with `cook build web --sitemap` ([#351](https://github.com/cooklang/cookcli/issues/351)) ([6db127a](https://github.com/cooklang/cookcli/commit/6db127a10a4e13ac18db31613380c57d7b554393))


### Bug Fixes

* **server:** avoid renameat2 SIGSYS on aarch64 Android (Termux) ([#353](https://github.com/cooklang/cookcli/issues/353)) ([46950ab](https://github.com/cooklang/cookcli/commit/46950ab35fbeaf15c16ddc954b7e1a4decab12bd)), closes [#349](https://github.com/cooklang/cookcli/issues/349)

## [0.30.0](https://github.com/cooklang/cookcli/compare/v0.29.1...v0.30.0) (2026-05-18)


### Features

* add cook build static-site generator ([#344](https://github.com/cooklang/cookcli/issues/344)) ([f6703df](https://github.com/cooklang/cookcli/commit/f6703dfd848acd1173b65430340cd39ee095ac9f))
* **shopping-list:** add --pantry and --ignore-pantry flags ([#340](https://github.com/cooklang/cookcli/issues/340)) ([dd5264b](https://github.com/cooklang/cookcli/commit/dd5264b33ea3310223378ab456e321d8788c2db5))
* **sync:** OAuth 2.0 device-code login for CLI and Docker users ([#347](https://github.com/cooklang/cookcli/issues/347)) ([6aa725c](https://github.com/cooklang/cookcli/commit/6aa725cd2b39d2fe6b5cc56fcbb719e4902d8f2a))


### Bug Fixes

* default new recipe path to current folder ([#332](https://github.com/cooklang/cookcli/issues/332)) ([#341](https://github.com/cooklang/cookcli/issues/341)) ([f8bde38](https://github.com/cooklang/cookcli/commit/f8bde38ef8344fed420c80095a92aa1324d93465))
* don't treat Windows drive-letter colons as scaling delimiter ([#338](https://github.com/cooklang/cookcli/issues/338)) ([4bc724d](https://github.com/cooklang/cookcli/commit/4bc724ddeb82920d34425c97dedb177361ed5da0)), closes [#335](https://github.com/cooklang/cookcli/issues/335)
* **server:** recognize `duration` and `time required` as `time` aliases ([#342](https://github.com/cooklang/cookcli/issues/342)) ([d685eaf](https://github.com/cooklang/cookcli/commit/d685eaf1fdaf7ef47e0f33b7d9306f14518f311e)), closes [#320](https://github.com/cooklang/cookcli/issues/320)

## [0.29.1](https://github.com/cooklang/cookcli/compare/v0.29.0...v0.29.1) (2026-04-24)


### Bug Fixes

* resolve menu recipe references from collection root in CLI ([#330](https://github.com/cooklang/cookcli/issues/330)) ([444f1c3](https://github.com/cooklang/cookcli/commit/444f1c30cc241715518f33eb3989e5fbff176cfc))
* scale menu recipe references by servings/yield ([#329](https://github.com/cooklang/cookcli/issues/329)) ([00d9a1c](https://github.com/cooklang/cookcli/commit/00d9a1ca2467acdd3841b5f99ea1110264ad951c))
* shop list other ordering ([d76a3b5](https://github.com/cooklang/cookcli/commit/d76a3b56bb76331a5da96d4bff1603a5f9da9b7d))

## [0.29.0](https://github.com/cooklang/cookcli/compare/v0.28.1...v0.29.0) (2026-04-14)


### Features

* live updates for shopping list page ([#325](https://github.com/cooklang/cookcli/issues/325)) ([3dd5e6f](https://github.com/cooklang/cookcli/commit/3dd5e6fff0e10da08acb93b1f51edfa15775aa1f))
* migrate shopping list to new format with checked state ([#318](https://github.com/cooklang/cookcli/issues/318)) ([7700032](https://github.com/cooklang/cookcli/commit/77000323a5f4e9b4eddf74e5b57e5c3b53b4969b))


### Bug Fixes

* escape single quotes in JS string literals to prevent XSS ([#326](https://github.com/cooklang/cookcli/issues/326)) ([9ee62ae](https://github.com/cooklang/cookcli/commit/9ee62ae6bd67d39b393c3e04d5fd6debdf1c2136))
* include menu freehand ingredients in web shopping list ([#324](https://github.com/cooklang/cookcli/issues/324)) ([069caee](https://github.com/cooklang/cookcli/commit/069caeea29a945141317bd9c1b1d4affb38bba50))
* ingredient and cookware names invisible when printing in dark mode ([#322](https://github.com/cooklang/cookcli/issues/322)) ([6b9602e](https://github.com/cooklang/cookcli/commit/6b9602e8eb4fc3d5c53387822d98d6d0dccb0bc8)), closes [#319](https://github.com/cooklang/cookcli/issues/319)
* unreadable plan card on shopping list in dark mode ([#323](https://github.com/cooklang/cookcli/issues/323)) ([282d221](https://github.com/cooklang/cookcli/commit/282d22161320862956c3a3042020be5c0de0f4bd))

## [0.28.1](https://github.com/cooklang/cookcli/compare/v0.28.0...v0.28.1) (2026-04-09)


### Bug Fixes

* remove openssl dependency to fix Linux release builds ([#317](https://github.com/cooklang/cookcli/issues/317)) ([f1d4d56](https://github.com/cooklang/cookcli/commit/f1d4d5648d2f45fbd6a12b3ab1eb275b561d5daa))
* resolve npm dependency security vulnerabilities ([e5d14f6](https://github.com/cooklang/cookcli/commit/e5d14f62279195ce1535b7b8f45bbd756345c7fc))

## [0.28.0](https://github.com/cooklang/cookcli/compare/v0.27.2...v0.28.0) (2026-04-08)


### Features

* add --url-prefix flag for reverse proxy subpath support ([#309](https://github.com/cooklang/cookcli/issues/309)) ([bdf4d32](https://github.com/cooklang/cookcli/commit/bdf4d32f23d57fa57bd6f1eac69c4f4640d3bee7))
* add Swedish to language switcher ([a5bb53f](https://github.com/cooklang/cookcli/commit/a5bb53fb20036266bd9afc7683329834777430e1))
* Added swedish translation ([#310](https://github.com/cooklang/cookcli/issues/310)) ([949109c](https://github.com/cooklang/cookcli/commit/949109c599435775d90e061c8ba0552bfc7a6bc1))
* update cooklang-import to 0.9.3 ([8d77122](https://github.com/cooklang/cookcli/commit/8d7712247b0b33470722de1f6859a8ceba0eef6e))


### Bug Fixes

* handle non-ASCII characters in pantry TOML keys ([#311](https://github.com/cooklang/cookcli/issues/311)) ([#313](https://github.com/cooklang/cookcli/issues/313)) ([1d3d4e5](https://github.com/cooklang/cookcli/commit/1d3d4e5824922de436f046c3f36543f5a5b697ba))
* improve cooking mode responsiveness on smartphones ([#306](https://github.com/cooklang/cookcli/issues/306)) ([515ec2f](https://github.com/cooklang/cookcli/commit/515ec2f7e25be5183e3712bea618d099ca5626ac))
* prevent print layout from truncating recipe content ([#307](https://github.com/cooklang/cookcli/issues/307)) ([67dd125](https://github.com/cooklang/cookcli/commit/67dd1252da0dfc5545e7698de87bf35f6dde2de3)), closes [#304](https://github.com/cooklang/cookcli/issues/304)

## [0.27.2](https://github.com/cooklang/cookcli/compare/v0.27.1...v0.27.2) (2026-04-02)


### Bug Fixes

* add "m" unit abbreviation, text-only timer test ([bc8fe3d](https://github.com/cooklang/cookcli/commit/bc8fe3d29548651bc88c110b071b5e28c7b12c74))
* address review feedback on Docker permission fix ([3da96e4](https://github.com/cooklang/cookcli/commit/3da96e4ccf20757f4759e7d104758ff8ee872970))
* address review feedback on JSON-LD schema output ([f288294](https://github.com/cooklang/cookcli/commit/f288294769cd48c2f724765378d00a8a31da5e1b))
* address second round of review feedback ([5ee1262](https://github.com/cooklang/cookcli/commit/5ee126263f9c94cddf92010c06ad3e0744d0ff0e))
* improve JSON-LD schema.org output for HowToStep ([8ef2b11](https://github.com/cooklang/cookcli/commit/8ef2b11c32eeb85ae8260f64eb7889874551280b))
* quote pantry section names containing spaces in TOML output ([7eb7c0c](https://github.com/cooklang/cookcli/commit/7eb7c0cb6b2d51d05447a605960b576fbece1e58))
* quote pantry section names containing spaces in TOML output ([818f785](https://github.com/cooklang/cookcli/commit/818f785a747893a6ab21e56b1c4b84888c0b3cae)), closes [#292](https://github.com/cooklang/cookcli/issues/292)
* quote section name with space in seed pantry.conf ([af7623f](https://github.com/cooklang/cookcli/commit/af7623f9d01b499c0a9b95a1659df0dc31cf399f))
* remove unused import, add zero-duration timer guard test ([ac3e11a](https://github.com/cooklang/cookcli/commit/ac3e11af7075999a56373976aaf7758f2f1c4eb1))
* resolve Docker volume permission issues when creating recipes ([7363ca7](https://github.com/cooklang/cookcli/commit/7363ca7a326549d775d1f1d8ff2c50795d3560db))
* resolve Docker volume permission issues when creating recipes ([af5a1ee](https://github.com/cooklang/cookcli/commit/af5a1eecda3bf8ae42fef4d284f3397792b9801e)), closes [#287](https://github.com/cooklang/cookcli/issues/287)
* use existing sections in pantry Add Item form ([4ad0e51](https://github.com/cooklang/cookcli/commit/4ad0e51d956994b22c4b7103b60b9141c55e85e5))
* use existing sections in pantry Add Item form ([08233b7](https://github.com/cooklang/cookcli/commit/08233b766edfbd61bb38a6218bd4c58a8f0bb3b3)), closes [#293](https://github.com/cooklang/cookcli/issues/293)

## [0.27.1](https://github.com/cooklang/cookcli/compare/v0.27.0...v0.27.1) (2026-03-24)


### Bug Fixes

* filter artifact download in release pipeline ([ce89c4c](https://github.com/cooklang/cookcli/commit/ce89c4cb8c0cb07a90b62afab6744e50dcc26b39))
* filter artifact download to skip docker build cache in release pipeline ([3afa5d9](https://github.com/cooklang/cookcli/commit/3afa5d9c7dc074a7791854c41c0ea4a805a9fea2))

## [0.27.0](https://github.com/cooklang/cookcli/compare/v0.26.0...v0.27.0) (2026-03-23)


### Features

* add fuzzy file reference autocomplete in editor ([5a46e6f](https://github.com/cooklang/cookcli/commit/5a46e6f6ffae4181dee46d41ada752f4518ca3c5))


### Bug Fixes

* simplify regex patterns in editor completion ([5b8f35e](https://github.com/cooklang/cookcli/commit/5b8f35ebb4a635308160982b42c70da8e70c5346))

## [0.26.0](https://github.com/cooklang/cookcli/compare/v0.25.1...v0.26.0) (2026-03-10)


### Features

* add CRUD subcommands to pantry CLI ([e97ca56](https://github.com/cooklang/cookcli/commit/e97ca56a29e36af11d769b88d576aa5974942d7c))
* make Docker setup reusable and add automated image publishing ([c971bec](https://github.com/cooklang/cookcli/commit/c971bec9670dc567984230e5c263ef77a695b2ee))


### Bug Fixes

* improve cook mode scroll, dark mode logo contrast, and print styles ([#264](https://github.com/cooklang/cookcli/issues/264), [#267](https://github.com/cooklang/cookcli/issues/267), [#268](https://github.com/cooklang/cookcli/issues/268)) ([64bd968](https://github.com/cooklang/cookcli/commit/64bd968f8464c588e5f6a94bb2519de3983c2d32))
* resolve two failing UI tests in CI ([7e55b67](https://github.com/cooklang/cookcli/commit/7e55b673a548c1b65233ecf7c4c0e941aa74119e))

## [0.25.1](https://github.com/cooklang/cookcli/compare/v0.25.0...v0.25.1) (2026-03-09)


### Features

* consolidate aisle.conf ingredients with synonyms ([584c3f9](https://github.com/cooklang/cookcli/commit/584c3f975b5e01cebed8925138765a6997f21f1b))
* group related ingredients in seed aisle.conf ([198ac19](https://github.com/cooklang/cookcli/commit/198ac198c3c73f30a7780bcac233acd463a3ae56))
* redesign seed folder to showcase Cooklang spec features ([fb5ec1c](https://github.com/cooklang/cookcli/commit/fb5ec1c5cda5d8dbe45b5c0757c7febdfab7d5d2))


### Miscellaneous Chores

* release 0.25.1 ([e9cb96a](https://github.com/cooklang/cookcli/commit/e9cb96abf949eae440919bc2491e3248872cc769))

## [0.25.0](https://github.com/cooklang/cookcli/compare/v0.24.0...v0.25.0) (2026-03-08)


### Features

* add GET /api/menus endpoint for listing menu files ([08d4f93](https://github.com/cooklang/cookcli/commit/08d4f93ddc051c9b758f913144083d0fef042fc4))
* add GET /api/menus/*path endpoint for parsed menu data ([07374ae](https://github.com/cooklang/cookcli/commit/07374ae91021ef9dce0ca33596fd2e1246d1103b))
* add GET /api/stats endpoint for recipe and menu counts ([5bfdb04](https://github.com/cooklang/cookcli/commit/5bfdb040a7ea4c3d8d3496e016081d6c1f94febb))
* add pantry expiring and depleted API endpoints ([92b8de0](https://github.com/cooklang/cookcli/commit/92b8de00ab6ca366d91540ea2599caba38262649))
* show today's menu banner on recipes page ([be5710e](https://github.com/cooklang/cookcli/commit/be5710ec886d6b9987cc18442af568661a2b9b44))
* show today's menu banner on recipes page ([5e6ff53](https://github.com/cooklang/cookcli/commit/5e6ff53cf31bdee7918d25751f7f24672ca5b5a5))


### Bug Fixes

* compile regexes once with LazyLock in menus handler ([bbfc0a8](https://github.com/cooklang/cookcli/commit/bbfc0a893cac6df49ad701ff34ed4b553198fd0c))
* make menu print view compact while keeping comfortable screen layout ([260d56b](https://github.com/cooklang/cookcli/commit/260d56b972fde69871a3e6f5afe12ba91ed5f707))
* show ingredient quantities in shopping list print view ([8827e2e](https://github.com/cooklang/cookcli/commit/8827e2ecbc90e08fc7a2bf61302ae716df0d034c))
* simplify today's menu banner, remove meal pills and fix button padding ([26c06fd](https://github.com/cooklang/cookcli/commit/26c06fd94bf1442690fa148dc66c4b952fbe7621))

## [0.24.0](https://github.com/cooklang/cookcli/compare/v0.23.0...v0.24.0) (2026-03-03)


### Features

* add cookcloud sync dependencies ([9187785](https://github.com/cooklang/cookcli/commit/91877855367febef2113ea9a852da011ca0a17bc))
* add CookCloud Sync section to Preferences page ([fc6453f](https://github.com/cooklang/cookcli/commit/fc6453f42d2bdf15f4d4a565aae7dec01398d7af))
* add CookCloud sync to CLI server ([fd294d2](https://github.com/cooklang/cookcli/commit/fd294d24398cbdf13046df9c8d247ac98e434bdd))
* add cooking_mode_ingredients field to RecipeSection ([8093673](https://github.com/cooklang/cookcli/commit/8093673d8437a8c90a7ebbc116cb96a9483d8f5d))
* add Docker build/push workflow with versioned images on ghcr.io ([feee70c](https://github.com/cooklang/cookcli/commit/feee70c0e0a586f211d0827dc879f71cf7ec0b98))
* add root docker-compose.yml, remove outdated docker/ directory ([0e5a4cc](https://github.com/cooklang/cookcli/commit/0e5a4cc78bbea70c5cb947428e84da0b33579cd4))
* add sync API endpoints (status, login, logout) ([8f879f9](https://github.com/cooklang/cookcli/commit/8f879f94becf1d265c5e5db867b3d89cfdf48af1))
* add sync session and endpoint modules ([dc4f652](https://github.com/cooklang/cookcli/commit/dc4f652eb47dbf36282ba842d716c8769b3b597f))
* allow --host to take an optional IP argument ([a496cf1](https://github.com/cooklang/cookcli/commit/a496cf103209ddaf298075aedd57b90af00dbc94))
* make sync a default feature, exclude from Docker demo image ([ffe74b6](https://github.com/cooklang/cookcli/commit/ffe74b6e088c845eeb0d093482cfb3fec780d5b1))
* make sync an optional feature flag ([01d0744](https://github.com/cooklang/cookcli/commit/01d07443f6ae6fdf9fb00160fc88c3d06164ff5a))
* populate cooking mode with uncombined aisle-sorted ingredients ([b278636](https://github.com/cooklang/cookcli/commit/b2786364f199bb13cd57f529a99478da2e4a710d))
* replace Dockerfile with multi-stage build for demo deployment ([c47ebf8](https://github.com/cooklang/cookcli/commit/c47ebf8697b9bb6a2b9bf92f661a43be3d180ed4))
* start sync on server boot with graceful shutdown ([37d90c5](https://github.com/cooklang/cookcli/commit/37d90c50eaf7d4a2700c9ff781124d34312b8194))


### Bug Fixes

* add warning log on aisle file read failure in recipe handler ([0675c86](https://github.com/cooklang/cookcli/commit/0675c8672e3f45a1a4367b244a26518e0871cdfe))
* address PR review feedback for sync implementation ([151500d](https://github.com/cooklang/cookcli/commit/151500d118f5d074b954ae3f037e59a4d945af3c))
* address review feedback for sync security, correctness, and UX ([33334ff](https://github.com/cooklang/cookcli/commit/33334ff53d663da603a395f054b4b1fe1407a440))
* align dev-dependency reqwest version with main dependency ([02eee0c](https://github.com/cooklang/cookcli/commit/02eee0c6677200bba9465d14fa4e8cfb69528d97))
* correct ENTRYPOINT arg order and add Docker build caching ([3631ce1](https://github.com/cooklang/cookcli/commit/3631ce131098504e1b6530401dbac2ac415250a0))
* detect finished sync task and reflect accurate status in UI ([4b3449d](https://github.com/cooklang/cookcli/commit/4b3449d21f11826ed2383e7c9e9676fd534c0e51))
* pin Docker builder stage to rust:bookworm for GLIBC compatibility ([d58e8bd](https://github.com/cooklang/cookcli/commit/d58e8bda0a6d158a61584d71d891c6ab1638356b))
* sync bugs and code quality improvements ([9fc2fd8](https://github.com/cooklang/cookcli/commit/9fc2fd893ca50127124f77b5acd96992337654e6))
* updated sync ([bc86889](https://github.com/cooklang/cookcli/commit/bc86889b0c6064d9b902e1e835fadda197750a1e))
* use plain styling for CookCloud Sync section on preferences page ([9a0aefe](https://github.com/cooklang/cookcli/commit/9a0aefe27ed5e9aaee71df3f3e26433526c53f32))
* use published cooklang 0.18.2 and async aisle file read ([b1bd463](https://github.com/cooklang/cookcli/commit/b1bd463161965c5cbcfac47b4262760b4b031fdd))
* use try_lock for sync handle to avoid blocking_lock panic ([9313be8](https://github.com/cooklang/cookcli/commit/9313be8e2e1eb7d918089ddf99952c4659854a96))

## [0.23.0](https://github.com/cooklang/cookcli/compare/v0.22.0...v0.23.0) (2026-02-16)


### Features

* add print support for shopping list page ([9a0e984](https://github.com/cooklang/cookcli/commit/9a0e984c8a85df89f6a63f8593d3121f90710f83))
* **cooking-mode:** add 'c' keyboard shortcut for cooking mode ([3542bf0](https://github.com/cooklang/cookcli/commit/3542bf0e5830c6beda6fe13eb7b7859a0e5480fc))
* **cooking-mode:** add Close button to done card ([b5b6ab1](https://github.com/cooklang/cookcli/commit/b5b6ab1e3bde8a94295ee91d7aea5bd67469122f))
* **cooking-mode:** add cooking mode JS with carousel, swipe, and wake lock ([a6b0d21](https://github.com/cooklang/cookcli/commit/a6b0d2159987860ee0725fb63342c9dcd8e35b8e))
* **cooking-mode:** add cooking mode stylesheet ([9fe34f9](https://github.com/cooklang/cookcli/commit/9fe34f95d93f73eebb895c3f6fddf48ee2ab02ba))
* **cooking-mode:** add scroll wheel navigation between cards ([54bcee2](https://github.com/cooklang/cookcli/commit/54bcee293821899e0fb56905998562585ffad1b0))
* **cooking-mode:** add Start Cooking button to recipe page ([4ec7aa4](https://github.com/cooklang/cookcli/commit/4ec7aa4a7b1a3871ecdb3837801f340520b7dedf))
* **cooking-mode:** add tap-to-crossout for mise en place ingredients ([b215e16](https://github.com/cooklang/cookcli/commit/b215e16ed007487e98f983d9ae652011c36a290a))
* **cooking-mode:** click prev/next cards to navigate ([171f49d](https://github.com/cooklang/cookcli/commit/171f49dacf27cda4e261e3669bfae11a69af0787))
* **cooking-mode:** embed recipe JSON data in template ([d98b0dd](https://github.com/cooklang/cookcli/commit/d98b0dd71a314a148504d0b8632fd549f7a88fcb))
* **cooking-mode:** include cooking mode CSS and JS in recipe template ([78816e4](https://github.com/cooklang/cookcli/commit/78816e400b76cd665dd6c756bf6e49bcc528c506))
* **cooking-mode:** smart swipe — scroll within card, navigate at boundaries ([7478a0c](https://github.com/cooklang/cookcli/commit/7478a0c7f842854f6e098ae71a232b2755e451e7))
* propagate server error messages to UI ([dec59f1](https://github.com/cooklang/cookcli/commit/dec59f1f944ffe65881caf3f68c5c1c68b04704e))
* remove print buttons from recipe and shopping list views ([0f31e03](https://github.com/cooklang/cookcli/commit/0f31e03973597442294ba73aa08a114d21ab09a0))


### Bug Fixes

* **cooking-mode:** address PR feedback for code quality and accessibility ([d033f8c](https://github.com/cooklang/cookcli/commit/d033f8c4b09437a69162e8ef81e847bfe5a24f7d))
* **cooking-mode:** escape &lt;/script&gt; sequences in embedded JSON ([5758f0e](https://github.com/cooklang/cookcli/commit/5758f0ec5fec17591573ae221c390866fe5cddf1))
* **cooking-mode:** remove recipe name from done card ([e728adb](https://github.com/cooklang/cookcli/commit/e728adb8992296f8904cd58ae03c6516827c8118))
* improve pantry page layout on small screens ([5d65401](https://github.com/cooklang/cookcli/commit/5d65401107043512690d6da62cbacfb0066ef804))
* preserve all pantry item attributes when quantity is present ([d4e538a](https://github.com/cooklang/cookcli/commit/d4e538a98f773872d3ecfef2c517563b67218b68)), closes [#249](https://github.com/cooklang/cookcli/issues/249)
* render fractional quantities with units in shopping list ([3766200](https://github.com/cooklang/cookcli/commit/3766200ec4225a06589f8fd7cde1ea6a1a1665fe)), closes [#258](https://github.com/cooklang/cookcli/issues/258)
* reset step numbers per section in recipe and cooking mode ([acb51f1](https://github.com/cooklang/cookcli/commit/acb51f16cad1b6885d19cf6443fbf303a7749b06))

## [0.22.0](https://github.com/cooklang/cookcli/compare/v0.21.0...v0.22.0) (2026-02-10)


### Features

* add keyboard shortcuts for web UI ([cb1d99d](https://github.com/cooklang/cookcli/commit/cb1d99dc83d1102026af826c2121c912bfb14a05)), closes [#248](https://github.com/cooklang/cookcli/issues/248)
* support backslash line breaks for formatting in steps and notes ([40f4987](https://github.com/cooklang/cookcli/commit/40f4987753a07f5d3e8fa8886974d357f00f2625))


### Bug Fixes

* allow dirty working directory for cargo publish and format code ([36b0ec0](https://github.com/cooklang/cookcli/commit/36b0ec01ca300eb09bfa72847763992c2539d571))
* issues with line break ([5edc0ec](https://github.com/cooklang/cookcli/commit/5edc0ec2a93091aa5fb34de4d233e3a19b0feae2))
* optimize web UI layout for tablet-sized screens ([2e1d1b7](https://github.com/cooklang/cookcli/commit/2e1d1b7005521ac28ef0c1fb72960dfa56a57547))
* resolve clippy warnings for unnecessary_unwrap ([d38e669](https://github.com/cooklang/cookcli/commit/d38e669401d2ae0571d4484eea41c45eb6bae929))
* update dependencies to resolve security vulnerabilities ([52ec667](https://github.com/cooklang/cookcli/commit/52ec667f167acdb916216d2ff418c80e39c2baae))
* use if-let instead of is_some + unwrap for ingredient references ([22440a6](https://github.com/cooklang/cookcli/commit/22440a6f95a29ae6f16261da72e22ad2e3c9fdd7))

## [0.21.0](https://github.com/cooklang/cookcli/compare/v0.20.0...v0.21.0) (2026-01-21)


### Features

* **api:** add GET /api/recipes/raw/{path} endpoint ([423c0c6](https://github.com/cooklang/cookcli/commit/423c0c66d21205b59cfecbfd02120310896f0417))
* **api:** add PUT /api/recipes/{path} endpoint ([59da892](https://github.com/cooklang/cookcli/commit/59da892e4c1df24376ca0c0470c5378edf1866d1))
* **editor:** add autosave, remove preview, rename Cancel to Back ([0fef824](https://github.com/cooklang/cookcli/commit/0fef824746e2065cb01f7c552fbbf0e402b528a9))
* **editor:** add CodeMirror editor entry point ([a22bf4a](https://github.com/cooklang/cookcli/commit/a22bf4aeca43f0a46afa916a03e32889b23c4f9c))
* **editor:** add Cooklang syntax mode for CodeMirror 6 ([42bcebb](https://github.com/cooklang/cookcli/commit/42bcebbc04404456263f6fb3ee90c92ef0c315f7))
* **editor:** add delete recipe, improve editor UX ([f64365b](https://github.com/cooklang/cookcli/commit/f64365bb5efad413b980e48770687caff97cc212))
* **editor:** add LSP connection status indicator ([72d007a](https://github.com/cooklang/cookcli/commit/72d007acb9460f680cf363c58727a71b8d9e3dd6))
* **editor:** add LSP document synchronization ([14baf81](https://github.com/cooklang/cookcli/commit/14baf81850808d4cb2d4628d4dfad7ce39426746))
* **editor:** add LSP-powered autocomplete ([28b95aa](https://github.com/cooklang/cookcli/commit/28b95aa7d1b9feb13c23059e69e7dcac3906dcc1))
* **editor:** add new recipe creation page ([20fd5f4](https://github.com/cooklang/cookcli/commit/20fd5f4d726725c907461a9eb662bd29f4ef6dca))
* **editor:** add preview toggle ([1f40bb6](https://github.com/cooklang/cookcli/commit/1f40bb677c64d57d89111bb3f83ea39b51ad4882))
* **editor:** display LSP diagnostics in editor ([30e34b9](https://github.com/cooklang/cookcli/commit/30e34b93e00cb8ec310330e371741811452a7fb2))
* **editor:** integrate CodeMirror with syntax highlighting ([3d8849e](https://github.com/cooklang/cookcli/commit/3d8849e2bdbe71e3fc2de385f59315df97bc3454))
* **editor:** Phase 4 - LSP client & full features ([8e5f98f](https://github.com/cooklang/cookcli/commit/8e5f98f38b7b6416c6eab55fd141c2f3906c4043))
* **i18n:** add editor translation keys ([abb341c](https://github.com/cooklang/cookcli/commit/abb341c8051235f806e57cb21dd0b3209cba24c1))
* **i18n:** add LSP status translation keys ([39ce0fa](https://github.com/cooklang/cookcli/commit/39ce0faf670227b600ea43060660147de0673dfc))
* improve PWA [#239](https://github.com/cooklang/cookcli/issues/239) ([aacebac](https://github.com/cooklang/cookcli/commit/aacebac355758fa4e5e2b969a78d8875091b2f64))
* **lsp:** add WebSocket to LSP subprocess bridge ([7e0d6d7](https://github.com/cooklang/cookcli/commit/7e0d6d71ccfd3bbd9006ab63f2d0d554d0ad9d7c))
* **lsp:** register WebSocket LSP endpoint at /api/ws/lsp ([a02251d](https://github.com/cooklang/cookcli/commit/a02251d59367cb9ed3f7aca96451a122a977b4b2))
* **ui:** add /edit/{path} route for recipe editor ([d7a30b9](https://github.com/cooklang/cookcli/commit/d7a30b9bd5cd6e7f5074443cef9aaaf3f74e022f))
* **ui:** add Edit button to menu page ([fd669e4](https://github.com/cooklang/cookcli/commit/fd669e4793cad1ee3de866c2459720e06ea385ab))
* **ui:** add Edit button to recipe detail page ([c84896f](https://github.com/cooklang/cookcli/commit/c84896f673fbd336b71d8bdeb061ebe91c9089af))
* **ui:** add editor template with textarea ([405cae3](https://github.com/cooklang/cookcli/commit/405cae34a3e485f5b3ca5a1dbcad099bf125f7aa))
* **ui:** add New Recipe button to recipes list ([926e069](https://github.com/cooklang/cookcli/commit/926e069d348942290aaede43904d6b22cdf66c55))


### Bug Fixes

* add 1MB request body size limit ([8ffd54a](https://github.com/cooklang/cookcli/commit/8ffd54a5ef3e57df5b1e89f7ae7f0c2baa9643b9))
* address TOCTOU race condition in create_recipe ([ad14fa8](https://github.com/cooklang/cookcli/commit/ad14fa8cf892da88a25033c5c17decbce22f5e35))
* clippy ([252905c](https://github.com/cooklang/cookcli/commit/252905cabd6f7e5acd431a1d6c4607aa9f6dd836))
* display errors to user via toast notifications ([ae6d1da](https://github.com/cooklang/cookcli/commit/ae6d1da379d167801462f5ddf612abbf94985ea8))
* **editor:** address code review feedback for recipe creation ([7343753](https://github.com/cooklang/cookcli/commit/7343753b82c0b7af17f80d49ce2586e72602eea1))
* **editor:** pass base_path to LSP for aisle.conf loading ([35dfc04](https://github.com/cooklang/cookcli/commit/35dfc045f415c9e2b0832ca19d3650072fe1e85d))
* **editor:** prevent HTML escaping of JSON in template ([af31eb9](https://github.com/cooklang/cookcli/commit/af31eb9be833e9eb0a095a891cddbab7f0ead3fb))
* **editor:** reset line-scoped states and fix Makefile clean target ([20a3063](https://github.com/cooklang/cookcli/commit/20a3063cce388a182d05325978d9bfb7cb97d3d6))
* **editor:** use HighlightStyle for proper syntax highlighting ([cce9148](https://github.com/cooklang/cookcli/commit/cce914891b21887afd3cd2ffae2599956f7426b6))
* fmt ([0f0e48e](https://github.com/cooklang/cookcli/commit/0f0e48eb4ca58dc1f4b3ca6abea7e1615fb2602b))
* fmt ([f919af2](https://github.com/cooklang/cookcli/commit/f919af2b5a58e3cab0695a1e28b26e17a6a37d94))
* improve LSP bridge task cleanup and document buffer size ([88dadc0](https://github.com/cooklang/cookcli/commit/88dadc0c516b9cc783b924891890078891537906))
* lsp version ([c9447dc](https://github.com/cooklang/cookcli/commit/c9447dcc8a2101a908a92244821ebd6bb6d3dc2e))
* use published language srver ([197e528](https://github.com/cooklang/cookcli/commit/197e5281bb8eb4a98eb4a84882e65e41d47eeed4))
* use spawn_blocking for synchronous canonicalize calls ([8505956](https://github.com/cooklang/cookcli/commit/85059563c160e9d64674fdda1f0bd9432dace191))
* use tokio::fs for async file deletion in recipe_delete ([5e2b90c](https://github.com/cooklang/cookcli/commit/5e2b90c877fc78fcb503c56ba7b108336612c8ba))
* use tokio::fs for async file operations in recipe_save ([8be79a0](https://github.com/cooklang/cookcli/commit/8be79a059384ce6748964ef248068dfd8e84bf1b))
* use tokio::fs for async file reading in edit_page ([37a31f9](https://github.com/cooklang/cookcli/commit/37a31f97c27794ceee6d1a8ca54a8888e9e4401e))
* use tokio::fs for async file reading in pantry_page ([521575f](https://github.com/cooklang/cookcli/commit/521575f9cf0e88da7dd1a561de11710633e09b9c))
* use tokio::fs for async file reading in recipe_raw ([d2ce797](https://github.com/cooklang/cookcli/commit/d2ce79714855f73a402302f9bd057f09fdd399bc))
* validate filename before sanitization in create_recipe ([e0f4bae](https://github.com/cooklang/cookcli/commit/e0f4bae1d9459dcdac8cc1c6da587111b33bfa90))

## [0.20.0](https://github.com/cooklang/cookcli/compare/v0.19.3...v0.20.0) (2026-01-16)


### Features

* add cook lsp subcommand for language server support ([2d12e09](https://github.com/cooklang/cookcli/commit/2d12e09fdafd53e98abe958efa51799ad6873ae3))
* also publish in crate ([e42ed51](https://github.com/cooklang/cookcli/commit/e42ed5169488a5c21b10336bf0020c6944c10127))
* combine duplicate ingredients in recipe display ([debdbf0](https://github.com/cooklang/cookcli/commit/debdbf06de58e8c8723a8c249fe1d466ecd946bc))
* combine duplicate ingredients in web UI recipe display ([5f57b18](https://github.com/cooklang/cookcli/commit/5f57b181aa6826ae7a71b696d633d7897ff03050))
* log context paths in LSP for debugging ([8d372cd](https://github.com/cooklang/cookcli/commit/8d372cd9a29adf9b215ea0da085e6604946d1ca9))


### Bug Fixes

* display more context for errors ([5b0126a](https://github.com/cooklang/cookcli/commit/5b0126ab98d05bc377c2023d50132757c6e4d73b))
* extra space removed [#226](https://github.com/cooklang/cookcli/issues/226) ([4723b2d](https://github.com/cooklang/cookcli/commit/4723b2df40f9655a6b2bcfd4ecff9bb936ed45f3))

## [0.19.3](https://github.com/cooklang/cookcli/compare/v0.19.2...v0.19.3) (2026-01-04)


### Bug Fixes

* respect explicit low thresholds in pantry depleted command ([f2f8371](https://github.com/cooklang/cookcli/commit/f2f83717fe3d4533777785d78764f78659ed0f6f)), closes [#228](https://github.com/cooklang/cookcli/issues/228)
* update macOS runners from deprecated macOS-13 ([94cf605](https://github.com/cooklang/cookcli/commit/94cf60576a8967153d69706a963ddafca26f4fe8))

## [0.19.2](https://github.com/cooklang/cookcli/compare/v0.19.1...v0.19.2) (2025-12-28)


### Bug Fixes

* add Windows-specific snapshot for doctor validate test ([e543dbd](https://github.com/cooklang/cookcli/commit/e543dbd1c2c4fb87470f90bf9a1bac480f6c371a))
* use consistent path separator in doctor validate output ([f42d359](https://github.com/cooklang/cookcli/commit/f42d359fcf07422419d894270594f859f715bbc0))

## [0.19.1](https://github.com/cooklang/cookcli/compare/v0.19.0...v0.19.1) (2025-12-27)


### Features

* improve breadcrumb ([b9618a8](https://github.com/cooklang/cookcli/commit/b9618a855db56a9d114fb1ed6569cb43b0853076))
* remove ".cook" in the breadcrumb ([0cd458c](https://github.com/cooklang/cookcli/commit/0cd458c54ef285620993a5703d8223a166a98208))


### Bug Fixes

* add export of shopping list in markdown format ([11cbaa1](https://github.com/cooklang/cookcli/commit/11cbaa1740b93f91bc46b713be2cfd37cba58bbe))
* add export of shopping list in markdown format ([8a5e65c](https://github.com/cooklang/cookcli/commit/8a5e65cbae54b49706b1a481568841beab4e1c11))
* better alignment in the breadcrumb ([f148fdf](https://github.com/cooklang/cookcli/commit/f148fdfc25fbf2bb670b70611c7cbc8a94908320))
* notes are rendered in correct order between steps (web interface) ([e4ad193](https://github.com/cooklang/cookcli/commit/e4ad1933e426aa0df25b563d3bf3f25119ad85db))
* show pantry inventory even if pantry.conf is empty, but show link to preferences page only if pantry.conf is not found ([f535295](https://github.com/cooklang/cookcli/commit/f535295e93e8a96e36df442a095d8a97d306e9ea))
* use ingredient list with common names from aisle configuration ([61152c3](https://github.com/cooklang/cookcli/commit/61152c3a02f043f4fe9f16ff55e4527f7628fb93))


### Miscellaneous Chores

* release 0.19.1 ([4ded7b1](https://github.com/cooklang/cookcli/commit/4ded7b1a2fe5a2ea1a5e8666bbf0522339f7b620))

## [0.19.0](https://github.com/cooklang/cookcli/compare/v0.18.2...v0.19.0) (2025-11-26)


### Features

* add --allow-missing parameter for flexible pantry planning ([c30ffed](https://github.com/cooklang/cookcli/commit/c30ffedab452780d71b92bb45310fba8bafdf465))
* add --skip parameter to pantry plan command ([7441f8a](https://github.com/cooklang/cookcli/commit/7441f8a20142f197b21f7777193e6000e662245d))
* add pantry plan command to analyze ingredient usage ([04ed7b8](https://github.com/cooklang/cookcli/commit/04ed7b8960751a6a8c79ac9057a59d1388f346f0))
* added Cooking instructions ([4cbb414](https://github.com/cooklang/cookcli/commit/4cbb41414e6d587942ed2058bb6f2d35bf9f5e5b))
* added cookware ([f7490f3](https://github.com/cooklang/cookcli/commit/f7490f3b607fb79b8aa643313f5901be3d29c7a4))
* added metadata ([a836cc9](https://github.com/cooklang/cookcli/commit/a836cc9a3bbdb1477ab739e393e1e0b287118877))
* added tags ([d5121af](https://github.com/cooklang/cookcli/commit/d5121afebd90dcee951887e1b6b9b4fde86e2ec0))
* adjusted character escaping to Typst. This is a best effort since there is no official list. ([5825864](https://github.com/cooklang/cookcli/commit/582586428bb748210de83438c5718a69be79fee5))
* implemented simple header, footer and title but Style is not quite correct yet ([a6f4fe0](https://github.com/cooklang/cookcli/commit/a6f4fe0bfb7e3b320e1ad91b3183360e3ca285b7))
* ingredient list added. No multicol for now... ([01f5259](https://github.com/cooklang/cookcli/commit/01f525996c39157719435fe78a4eb9ea9cec2bc0))
* initial Hello World for Typst export ([f04790a](https://github.com/cooklang/cookcli/commit/f04790a43d75fbf1899596fbdbd039b55f7c565c))
* small adjustments ([02377a6](https://github.com/cooklang/cookcli/commit/02377a6de811998351527c86ba2b923b1f6885ff))


### Bug Fixes

* clean research ([8fddfd2](https://github.com/cooklang/cookcli/commit/8fddfd2f41f6ed53cc92a791f9c1f78dc1074107))
* minor cargo fmt changes ([eace0de](https://github.com/cooklang/cookcli/commit/eace0debf85f0bb883ed1819261ccd981ffae201))
* missing typst format ([d71cf71](https://github.com/cooklang/cookcli/commit/d71cf719f419207f2a2210b07b88ea3a1003ae5b))
* **server:** use filename for recipe path resolution ([3fba010](https://github.com/cooklang/cookcli/commit/3fba0102510d600f970758b9d62c4138d1b7d17f))
* **server:** use filename for recipe path resolution ([b22fc87](https://github.com/cooklang/cookcli/commit/b22fc87728586e7b5c309b525450de9bbb3f4332))
* Typst file extension ([94b1d2c](https://github.com/cooklang/cookcli/commit/94b1d2cba3e65c8600a4d82e1155b0641bf69b56))

## [0.18.2](https://github.com/cooklang/cookcli/compare/v0.18.1...v0.18.2) (2025-10-18)


### Bug Fixes

* always use base path for finding refsi ([338fbc7](https://github.com/cooklang/cookcli/commit/338fbc7abae99d1884d9473e4e7dae25144f4ce1))
* clippy ([ee687b9](https://github.com/cooklang/cookcli/commit/ee687b9810ece48e9bda21dbd8df29d0575f5b49))
* fmt ([2143f4a](https://github.com/cooklang/cookcli/commit/2143f4af21abaa915636c631c4f040300214a01e))
* proper separator ([1fd3f61](https://github.com/cooklang/cookcli/commit/1fd3f61bbf87834de9c35225b1072023e946b8ea))
* remove .claude ([2f21d24](https://github.com/cooklang/cookcli/commit/2f21d24aba457e4c460baab68500e7b11a8e7542))
* remove junk ([9c43d49](https://github.com/cooklang/cookcli/commit/9c43d49a4f4fe9aac01dceb64f4b69c0e87d25b0))
* return favicon https://github.com/cooklang/cookcli/issues/174 ([b807434](https://github.com/cooklang/cookcli/commit/b807434d11198e8ab4bc1986c966d6dac91d7184))
* review suggestions ([43add8b](https://github.com/cooklang/cookcli/commit/43add8b1b5769af7f205f7610cc4309e69457599))
* shorthand ingredients display ([1d36107](https://github.com/cooklang/cookcli/commit/1d3610753dd3d8a5b5696140fd84a775a6cf275c))
* shorthand ingredients display ([43287c7](https://github.com/cooklang/cookcli/commit/43287c7a6d0242ec0ccbefc4895c2345157d2748))
* spelling https://github.com/cooklang/cookcli/issues/123 ([b6d8d27](https://github.com/cooklang/cookcli/commit/b6d8d2731d917aa38404476f490fbd9b2a100a77))
* test ([db79534](https://github.com/cooklang/cookcli/commit/db7953425d504795fb81ff214fa175c3f75642ed))
* url separator ([88755ae](https://github.com/cooklang/cookcli/commit/88755ae3d429d8f14ba98662d8d49c64b47dc7d9))

## [0.18.1](https://github.com/cooklang/cookcli/compare/v0.18.0...v0.18.1) (2025-09-28)


### Bug Fixes

* clippy ([b860677](https://github.com/cooklang/cookcli/commit/b86067758b3e5b5d9394417a5d400fabf08aa298))
* remove discord badge ([f62b8c4](https://github.com/cooklang/cookcli/commit/f62b8c473c16c752dfedf8883596feb7340bb2f5))

## [0.18.0](https://github.com/cooklang/cookcli/compare/v0.17.2...v0.18.0) (2025-09-24)


### Features

* output latex format ([9930d99](https://github.com/cooklang/cookcli/commit/9930d99486a9535d1b63cb7991a5cc30c0098c84))
* output schema.org format ([c3beec7](https://github.com/cooklang/cookcli/commit/c3beec72f0da063b9402e11102667fbe3600f0af))

## [0.17.2](https://github.com/cooklang/cookcli/compare/v0.17.1...v0.17.2) (2025-09-19)


### Bug Fixes

* make self-update optional ([309af5e](https://github.com/cooklang/cookcli/commit/309af5e845240602aa6eef52d862fbc958070a4b))
* make self-update optional ([a0ab12b](https://github.com/cooklang/cookcli/commit/a0ab12b021bb364843cd4ceb3354d281f0a297c1))
* review ([96691aa](https://github.com/cooklang/cookcli/commit/96691aadf26df5ce99b5617fe2cb24f466e7c38d))

## [0.17.1](https://github.com/cooklang/cookcli/compare/v0.17.0...v0.17.1) (2025-09-18)


### Bug Fixes

* notarization ([aea70d2](https://github.com/cooklang/cookcli/commit/aea70d28e18a713a26f42b9a4f08de90b9a5ff7c))
* screenshots ([37914c6](https://github.com/cooklang/cookcli/commit/37914c6050a55bf252eb212f707f3d3bf679dda3))

## [0.17.0](https://github.com/cooklang/cookcli/compare/v0.16.0...v0.17.0) (2025-09-18)


### Features

* add support for keyboard ([6f75986](https://github.com/cooklang/cookcli/commit/6f7598696d7ef4f1b96bde46f1c4aed879e1eb0d))
* update command ([669899f](https://github.com/cooklang/cookcli/commit/669899f613f9fea9d6d09e5e62672b9c78954b30))


### Bug Fixes

* notarization issue ([8d9ba85](https://github.com/cooklang/cookcli/commit/8d9ba85065df3d776a2667c1d1723d53d04cb518))
* pantry integration with shop list ([85a9993](https://github.com/cooklang/cookcli/commit/85a9993c201b52f5d2101393da15a8018b657a02))

## [0.16.0](https://github.com/cooklang/cookcli/compare/v0.15.1...v0.16.0) (2025-09-16)


### Features

* add support for notes ([2afbfd9](https://github.com/cooklang/cookcli/commit/2afbfd9716211b7b21657cfced1f9c598b15456a))
* add support for sections ([de2dc6c](https://github.com/cooklang/cookcli/commit/de2dc6cf7f2f468d0d9745888e1a11342399b13f))
* dark mode ([9f6e3de](https://github.com/cooklang/cookcli/commit/9f6e3de4975ad9717cf47414e1118a69d56a6a9d))
* pantry command ([ea84f31](https://github.com/cooklang/cookcli/commit/ea84f314649c8bdf2766c85b5548b7b252193f99))
* pantry ui ([8a5867d](https://github.com/cooklang/cookcli/commit/8a5867dafdc859a5934bbb914b1afe387ad4e624))
* print recipe button ([4053236](https://github.com/cooklang/cookcli/commit/4053236525e305bf9a219f2c516dfa4021c6b46e))
* test setup ([e622860](https://github.com/cooklang/cookcli/commit/e622860ef1e373490faf9f7831470b45d46f2982))


### Bug Fixes

* ci ([4ce7af4](https://github.com/cooklang/cookcli/commit/4ce7af401a9be02d1a91e74758f13a6815ab8576))
* ci ([d3b4c77](https://github.com/cooklang/cookcli/commit/d3b4c77cc99bebbca6283c2b68f797427d9f624e))
* ci build ([0b023a3](https://github.com/cooklang/cookcli/commit/0b023a3f001f7a6656ee2a7e054892cce7d49cdd))
* pantry support now working ([62ba5e2](https://github.com/cooklang/cookcli/commit/62ba5e21ef4c28c2782f4f2900569fad50270bc3))
* shopping list goes recursive ([2e831a0](https://github.com/cooklang/cookcli/commit/2e831a05c915cc6714df361dd1210711a041ebb6))
* update actions ([26f65d6](https://github.com/cooklang/cookcli/commit/26f65d6524d45b70f0363b5d3967adb76fbce198))

## [0.15.1](https://github.com/cooklang/cookcli/compare/v0.15.1...v0.15.1) (2025-08-28)


### ⚠ BREAKING CHANGES

* use : as scaling factor delimiter

### Features

* add base path for shopping lists so we can lookup references ([a5c1a42](https://github.com/cooklang/cookcli/commit/a5c1a42fd3dfb1c3ca63cfb6454ca47110789853))
* add basic search ([94741e0](https://github.com/cooklang/cookcli/commit/94741e0e712ebea7bc79db41021df768dc750075))
* add cache ([91ec988](https://github.com/cooklang/cookcli/commit/91ec988b5bcbdf089c061761ce25e19b53e853a8))
* add servings ([9f539d9](https://github.com/cooklang/cookcli/commit/9f539d9c2e901f53785ecf3edbd962b47003b276))
* add support for templates ([881495f](https://github.com/cooklang/cookcli/commit/881495f8003b21fe1084b209a9428ef231632179))
* cook doctor ([d46b166](https://github.com/cooklang/cookcli/commit/d46b16607ba687501e2808703b0a9910db83a3b6))
* correct repo name ([d6a4d0d](https://github.com/cooklang/cookcli/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* detect cycle references ([3d9144f](https://github.com/cooklang/cookcli/commit/3d9144f66af5420440921a9e52883c9a8fc09b3c))
* diplay relative path for search results ([ac7f847](https://github.com/cooklang/cookcli/commit/ac7f847ef7dba190af678d47da736da0bebd707b))
* disable testing mode ([c46bf05](https://github.com/cooklang/cookcli/commit/c46bf05e1107f57f56f5490ff8ffd74c8c15f748))
* highlight sections in shopping list ([342db6c](https://github.com/cooklang/cookcli/commit/342db6c6b2ceb6fcc478476a00f49ec3b36adfad))
* implement basic reference scaling ([f193203](https://github.com/cooklang/cookcli/commit/f193203ed65b26b4f58c2cde4d244135b8996d7e))
* import recipe ([27dccf4](https://github.com/cooklang/cookcli/commit/27dccf4c34c94e4743d2772652138b8ad8494bf9))
* new UI ([e200582](https://github.com/cooklang/cookcli/commit/e2005823bd51ef9eba87859e68b4af30b8501d4a))
* recursively get ingredients for referenced recipes ([bdc71cd](https://github.com/cooklang/cookcli/commit/bdc71cdc5df0b09651d953a724a165cb14844c4a))
* render scale ([83a90bb](https://github.com/cooklang/cookcli/commit/83a90bb429adc5c966aad82cbf5915ed7c499184))
* search via UI ([1ca4c2a](https://github.com/cooklang/cookcli/commit/1ca4c2ac543ebea29efd9dc0b40b3f8f4a40930f))
* support references in read command ([fc50c00](https://github.com/cooklang/cookcli/commit/fc50c0026cba26cd6866ce4587fd9762a9e65c03))
* support references in shopping list command ([9a959d4](https://github.com/cooklang/cookcli/commit/9a959d40a1c19f3b4f8b40ecce2ce7d1f5bfe049))
* support references in UI recipe screen ([50867de](https://github.com/cooklang/cookcli/commit/50867de9a99d26d2c98aa3b58cb01181ee5853af))
* support references in UI shopping list ([5090b83](https://github.com/cooklang/cookcli/commit/5090b83e0e2637092f056a52006acc29dc0becd0))
* support scaling ([66595f7](https://github.com/cooklang/cookcli/commit/66595f7559fa714378daaed31b7ee7e898bf5a4a))
* test release ([e86c34b](https://github.com/cooklang/cookcli/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))
* update package name ([fe5cf9c](https://github.com/cooklang/cookcli/commit/fe5cf9c21e0e582ae1d79b454a25bf7e650383b3))


### Bug Fixes

* brew install cmd ([adf9bce](https://github.com/cooklang/cookcli/commit/adf9bced58e1f102a18371a698cd0a03cebff0f7))
* cargo publish to include ui ([0807f55](https://github.com/cooklang/cookcli/commit/0807f55c633ac9932a81f5b32e32b6a6052061e8))
* ci build ([0b023a3](https://github.com/cooklang/cookcli/commit/0b023a3f001f7a6656ee2a7e054892cce7d49cdd))
* ci build ([5f62c85](https://github.com/cooklang/cookcli/commit/5f62c854b51526e6557af918b2e32c49395d99d4))
* cleanup unused code ([5672dca](https://github.com/cooklang/cookcli/commit/5672dcaf576ee2af6cf10f923baf6f1a193792a2))
* clippy ([edd9f98](https://github.com/cooklang/cookcli/commit/edd9f98ecab984cf159e6b07a76b8cded2999d10))
* issue with . base path in server ([85b91b0](https://github.com/cooklang/cookcli/commit/85b91b04537903b80e05e4f2cbc3a666029a3c5f))
* log to stdout using tracing subscriber. ([2e3ddab](https://github.com/cooklang/cookcli/commit/2e3ddab44680231f9dbbca462c9b15ea1c3947b7)), closes [#94](https://github.com/cooklang/cookcli/issues/94)
* make cost report work ([3538d20](https://github.com/cooklang/cookcli/commit/3538d2043489df9bd0994ee22f648edd1a3e3da1))
* shopping list ([4b54689](https://github.com/cooklang/cookcli/commit/4b54689d981ea2cb8adfa89ab8fe5515de1a2ee8))
* UI datastructure ([9265dcf](https://github.com/cooklang/cookcli/commit/9265dcf1159f12339d4a7cb905bec954008216df))
* upgraded parser ([d6c791f](https://github.com/cooklang/cookcli/commit/d6c791fd4c5ffd415c51fd03aa06d9a9478c36bd))
* use macos12 ([20a45d1](https://github.com/cooklang/cookcli/commit/20a45d108360de68ebe3efdbdfc2a5eef1c8226d))
* version ([84996f9](https://github.com/cooklang/cookcli/commit/84996f9b2fb3a54bc7d6868c32855ee4dec8b602))

## [0.15.0](https://github.com/cooklang/cookcli/compare/v0.14.0...v0.15.0) (2025-08-28)


### Features

* cook doctor ([d46b166](https://github.com/cooklang/cookcli/commit/d46b16607ba687501e2808703b0a9910db83a3b6))
* new UI ([e200582](https://github.com/cooklang/cookcli/commit/e2005823bd51ef9eba87859e68b4af30b8501d4a))
* **UI**: Complete rewrite of web UI from Svelte to server-side rendered Askama templates with Tailwind CSS
* **doctor**: Add comprehensive recipe validation command with syntax checking, reference validation, and CI-friendly exit codes  
* **shopping-list**: Enhanced shopping list with persistent storage, menu support, and improved aggregation
* **recipes**: Add support for .menu files for weekly meal planning
* **server**: Improved server with better static file handling and shopping list persistence
* **import**: Add metadata output support with multiple formats (JSON, YAML, frontmatter) and metadata-only extraction option

### Bug Fixes

* Fix recipe reference resolution and scaling in shopping lists
* Improve error handling and user feedback across all commands

### Documentation

* Add comprehensive documentation for all commands in docs/ directory
* Add CLAUDE.md for AI-assisted development guidance
* Update README with detailed command examples and usage patterns

### Dependencies

* Update cooklang parser to latest version for improved parsing reliability

### Infrastructure

* Add Dockerfile for containerized deployments
* Improve Makefile with CSS build targets for Tailwind compilation
* Add npm package.json for frontend build tooling

## [0.14.0](https://github.com/cooklang/cookcli/compare/v0.13.0...v0.14.0) (2025-06-03)


### Features

* add basic search ([94741e0](https://github.com/cooklang/cookcli/commit/94741e0e712ebea7bc79db41021df768dc750075))
* add support for templates ([881495f](https://github.com/cooklang/cookcli/commit/881495f8003b21fe1084b209a9428ef231632179))
* diplay relative path for search results ([ac7f847](https://github.com/cooklang/cookcli/commit/ac7f847ef7dba190af678d47da736da0bebd707b))
* import recipe ([27dccf4](https://github.com/cooklang/cookcli/commit/27dccf4c34c94e4743d2772652138b8ad8494bf9))
* search via UI ([1ca4c2a](https://github.com/cooklang/cookcli/commit/1ca4c2ac543ebea29efd9dc0b40b3f8f4a40930f))


### Bug Fixes

* make cost report work ([3538d20](https://github.com/cooklang/cookcli/commit/3538d2043489df9bd0994ee22f648edd1a3e3da1))

## [0.13.0](https://github.com/cooklang/cookcli/compare/v0.13.0...v0.13.0) (2025-05-27)


### ⚠ BREAKING CHANGES

* use : as scaling factor delimiter

### Features

* add base path for shopping lists so we can lookup references ([a5c1a42](https://github.com/cooklang/cookcli/commit/a5c1a42fd3dfb1c3ca63cfb6454ca47110789853))
* add cache ([91ec988](https://github.com/cooklang/cookcli/commit/91ec988b5bcbdf089c061761ce25e19b53e853a8))
* add servings ([9f539d9](https://github.com/cooklang/cookcli/commit/9f539d9c2e901f53785ecf3edbd962b47003b276))
* correct repo name ([d6a4d0d](https://github.com/cooklang/cookcli/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* detect cycle references ([3d9144f](https://github.com/cooklang/cookcli/commit/3d9144f66af5420440921a9e52883c9a8fc09b3c))
* disable testing mode ([c46bf05](https://github.com/cooklang/cookcli/commit/c46bf05e1107f57f56f5490ff8ffd74c8c15f748))
* highlight sections in shopping list ([342db6c](https://github.com/cooklang/cookcli/commit/342db6c6b2ceb6fcc478476a00f49ec3b36adfad))
* implement basic reference scaling ([f193203](https://github.com/cooklang/cookcli/commit/f193203ed65b26b4f58c2cde4d244135b8996d7e))
* recursively get ingredients for referenced recipes ([bdc71cd](https://github.com/cooklang/cookcli/commit/bdc71cdc5df0b09651d953a724a165cb14844c4a))
* render scale ([83a90bb](https://github.com/cooklang/cookcli/commit/83a90bb429adc5c966aad82cbf5915ed7c499184))
* support references in read command ([fc50c00](https://github.com/cooklang/cookcli/commit/fc50c0026cba26cd6866ce4587fd9762a9e65c03))
* support references in shopping list command ([9a959d4](https://github.com/cooklang/cookcli/commit/9a959d40a1c19f3b4f8b40ecce2ce7d1f5bfe049))
* support references in UI recipe screen ([50867de](https://github.com/cooklang/cookcli/commit/50867de9a99d26d2c98aa3b58cb01181ee5853af))
* support references in UI shopping list ([5090b83](https://github.com/cooklang/cookcli/commit/5090b83e0e2637092f056a52006acc29dc0becd0))
* support scaling ([66595f7](https://github.com/cooklang/cookcli/commit/66595f7559fa714378daaed31b7ee7e898bf5a4a))
* test release ([e86c34b](https://github.com/cooklang/cookcli/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))
* update package name ([fe5cf9c](https://github.com/cooklang/cookcli/commit/fe5cf9c21e0e582ae1d79b454a25bf7e650383b3))


### Bug Fixes

* brew install cmd ([adf9bce](https://github.com/cooklang/cookcli/commit/adf9bced58e1f102a18371a698cd0a03cebff0f7))
* cargo publish to include ui ([0807f55](https://github.com/cooklang/cookcli/commit/0807f55c633ac9932a81f5b32e32b6a6052061e8))
* cleanup unused code ([5672dca](https://github.com/cooklang/cookcli/commit/5672dcaf576ee2af6cf10f923baf6f1a193792a2))
* clippy ([edd9f98](https://github.com/cooklang/cookcli/commit/edd9f98ecab984cf159e6b07a76b8cded2999d10))
* issue with . base path in server ([85b91b0](https://github.com/cooklang/cookcli/commit/85b91b04537903b80e05e4f2cbc3a666029a3c5f))
* log to stdout using tracing subscriber. ([2e3ddab](https://github.com/cooklang/cookcli/commit/2e3ddab44680231f9dbbca462c9b15ea1c3947b7)), closes [#94](https://github.com/cooklang/cookcli/issues/94)
* shopping list ([4b54689](https://github.com/cooklang/cookcli/commit/4b54689d981ea2cb8adfa89ab8fe5515de1a2ee8))
* UI datastructure ([9265dcf](https://github.com/cooklang/cookcli/commit/9265dcf1159f12339d4a7cb905bec954008216df))
* upgraded parser ([d6c791f](https://github.com/cooklang/cookcli/commit/d6c791fd4c5ffd415c51fd03aa06d9a9478c36bd))
* use macos12 ([20a45d1](https://github.com/cooklang/cookcli/commit/20a45d108360de68ebe3efdbdfc2a5eef1c8226d))
* version ([84996f9](https://github.com/cooklang/cookcli/commit/84996f9b2fb3a54bc7d6868c32855ee4dec8b602))


### Miscellaneous Chores

* release 0.13.0 ([60b3ee5](https://github.com/cooklang/cookcli/commit/60b3ee5e9f1c4fabf95e5c7d15b1cc836632772d))


### Code Refactoring

* use : as scaling factor delimiter ([6b2251c](https://github.com/cooklang/cookcli/commit/6b2251cc3ef16bb321d703658e2e67c99e0e9a33))

## [0.13.0](https://github.com/cooklang/cookcli/compare/v0.12.1...v0.13.0) (2025-05-27)


### ⚠ BREAKING CHANGES

* use : as scaling factor delimiter

### Features

* add base path for shopping lists so we can lookup references ([a5c1a42](https://github.com/cooklang/cookcli/commit/a5c1a42fd3dfb1c3ca63cfb6454ca47110789853))
* detect cycle references ([3d9144f](https://github.com/cooklang/cookcli/commit/3d9144f66af5420440921a9e52883c9a8fc09b3c))
* highlight sections in shopping list ([342db6c](https://github.com/cooklang/cookcli/commit/342db6c6b2ceb6fcc478476a00f49ec3b36adfad))
* implement basic reference scaling ([f193203](https://github.com/cooklang/cookcli/commit/f193203ed65b26b4f58c2cde4d244135b8996d7e))
* recursively get ingredients for referenced recipes ([bdc71cd](https://github.com/cooklang/cookcli/commit/bdc71cdc5df0b09651d953a724a165cb14844c4a))
* support references in read command ([fc50c00](https://github.com/cooklang/cookcli/commit/fc50c0026cba26cd6866ce4587fd9762a9e65c03))
* support references in shopping list command ([9a959d4](https://github.com/cooklang/cookcli/commit/9a959d40a1c19f3b4f8b40ecce2ce7d1f5bfe049))
* support references in UI recipe screen ([50867de](https://github.com/cooklang/cookcli/commit/50867de9a99d26d2c98aa3b58cb01181ee5853af))
* support references in UI shopping list ([5090b83](https://github.com/cooklang/cookcli/commit/5090b83e0e2637092f056a52006acc29dc0becd0))


### Bug Fixes

* brew install cmd ([adf9bce](https://github.com/cooklang/cookcli/commit/adf9bced58e1f102a18371a698cd0a03cebff0f7))
* cargo publish to include ui ([0807f55](https://github.com/cooklang/cookcli/commit/0807f55c633ac9932a81f5b32e32b6a6052061e8))


### Miscellaneous Chores

* release 0.13.0 ([60b3ee5](https://github.com/cooklang/cookcli/commit/60b3ee5e9f1c4fabf95e5c7d15b1cc836632772d))


### Code Refactoring

* use : as scaling factor delimiter ([6b2251c](https://github.com/cooklang/cookcli/commit/6b2251cc3ef16bb321d703658e2e67c99e0e9a33))

## [0.12.1](https://github.com/cooklang/cookcli/compare/v0.12.0...v0.12.1) (2025-05-22)


### Bug Fixes

* issue with . base path in server ([85b91b0](https://github.com/cooklang/cookcli/commit/85b91b04537903b80e05e4f2cbc3a666029a3c5f))

## [0.12.0](https://github.com/cooklang/cookcli/compare/v0.11.0...v0.12.0) (2025-05-21)


### Features

* add cache ([91ec988](https://github.com/cooklang/cookcli/commit/91ec988b5bcbdf089c061761ce25e19b53e853a8))
* add servings ([9f539d9](https://github.com/cooklang/cookcli/commit/9f539d9c2e901f53785ecf3edbd962b47003b276))
* correct repo name ([d6a4d0d](https://github.com/cooklang/cookcli/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* disable testing mode ([c46bf05](https://github.com/cooklang/cookcli/commit/c46bf05e1107f57f56f5490ff8ffd74c8c15f748))
* render scale ([83a90bb](https://github.com/cooklang/cookcli/commit/83a90bb429adc5c966aad82cbf5915ed7c499184))
* support scaling ([66595f7](https://github.com/cooklang/cookcli/commit/66595f7559fa714378daaed31b7ee7e898bf5a4a))
* test release ([e86c34b](https://github.com/cooklang/cookcli/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))
* update package name ([fe5cf9c](https://github.com/cooklang/cookcli/commit/fe5cf9c21e0e582ae1d79b454a25bf7e650383b3))


### Bug Fixes

* cleanup unused code ([5672dca](https://github.com/cooklang/cookcli/commit/5672dcaf576ee2af6cf10f923baf6f1a193792a2))
* clippy ([edd9f98](https://github.com/cooklang/cookcli/commit/edd9f98ecab984cf159e6b07a76b8cded2999d10))
* log to stdout using tracing subscriber. ([2e3ddab](https://github.com/cooklang/cookcli/commit/2e3ddab44680231f9dbbca462c9b15ea1c3947b7)), closes [#94](https://github.com/cooklang/cookcli/issues/94)
* shopping list ([4b54689](https://github.com/cooklang/cookcli/commit/4b54689d981ea2cb8adfa89ab8fe5515de1a2ee8))
* UI datastructure ([9265dcf](https://github.com/cooklang/cookcli/commit/9265dcf1159f12339d4a7cb905bec954008216df))
* upgraded parser ([d6c791f](https://github.com/cooklang/cookcli/commit/d6c791fd4c5ffd415c51fd03aa06d9a9478c36bd))
* use macos12 ([20a45d1](https://github.com/cooklang/cookcli/commit/20a45d108360de68ebe3efdbdfc2a5eef1c8226d))
* version ([84996f9](https://github.com/cooklang/cookcli/commit/84996f9b2fb3a54bc7d6868c32855ee4dec8b602))

## [0.11.0](https://github.com/cooklang/cookcli/compare/v0.10.0...v0.11.0) (2025-05-21)


### Features

* add servings ([9f539d9](https://github.com/cooklang/cookcli/commit/9f539d9c2e901f53785ecf3edbd962b47003b276))
* render scale ([83a90bb](https://github.com/cooklang/cookcli/commit/83a90bb429adc5c966aad82cbf5915ed7c499184))
* support scaling ([66595f7](https://github.com/cooklang/cookcli/commit/66595f7559fa714378daaed31b7ee7e898bf5a4a))
* update package name ([fe5cf9c](https://github.com/cooklang/cookcli/commit/fe5cf9c21e0e582ae1d79b454a25bf7e650383b3))


### Bug Fixes

* cleanup unused code ([5672dca](https://github.com/cooklang/cookcli/commit/5672dcaf576ee2af6cf10f923baf6f1a193792a2))
* clippy ([edd9f98](https://github.com/cooklang/cookcli/commit/edd9f98ecab984cf159e6b07a76b8cded2999d10))
* UI datastructure ([9265dcf](https://github.com/cooklang/cookcli/commit/9265dcf1159f12339d4a7cb905bec954008216df))

## [0.10.0](https://github.com/cooklang/cookcli/compare/v0.9.0...v0.10.0) (2025-01-26)


### Features

* add cache ([91ec988](https://github.com/cooklang/cookcli/commit/91ec988b5bcbdf089c061761ce25e19b53e853a8))
* correct repo name ([d6a4d0d](https://github.com/cooklang/cookcli/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* disable testing mode ([c46bf05](https://github.com/cooklang/cookcli/commit/c46bf05e1107f57f56f5490ff8ffd74c8c15f748))
* test release ([e86c34b](https://github.com/cooklang/cookcli/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))


### Bug Fixes

* log to stdout using tracing subscriber. ([2e3ddab](https://github.com/cooklang/cookcli/commit/2e3ddab44680231f9dbbca462c9b15ea1c3947b7)), closes [#94](https://github.com/cooklang/cookcli/issues/94)
* shopping list ([4b54689](https://github.com/cooklang/cookcli/commit/4b54689d981ea2cb8adfa89ab8fe5515de1a2ee8))
* upgraded parser ([d6c791f](https://github.com/cooklang/cookcli/commit/d6c791fd4c5ffd415c51fd03aa06d9a9478c36bd))
* use macos12 ([20a45d1](https://github.com/cooklang/cookcli/commit/20a45d108360de68ebe3efdbdfc2a5eef1c8226d))
* version ([84996f9](https://github.com/cooklang/cookcli/commit/84996f9b2fb3a54bc7d6868c32855ee4dec8b602))

## [0.9.0](https://github.com/cooklang/cookcli/compare/v0.8.1...v0.9.0) (2025-01-26)


### Features

* add cache ([91ec988](https://github.com/cooklang/cookcli/commit/91ec988b5bcbdf089c061761ce25e19b53e853a8))
* correct repo name ([d6a4d0d](https://github.com/cooklang/cookcli/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* disable testing mode ([c46bf05](https://github.com/cooklang/cookcli/commit/c46bf05e1107f57f56f5490ff8ffd74c8c15f748))
* test release ([e86c34b](https://github.com/cooklang/cookcli/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))


### Bug Fixes

* log to stdout using tracing subscriber. ([2e3ddab](https://github.com/cooklang/cookcli/commit/2e3ddab44680231f9dbbca462c9b15ea1c3947b7)), closes [#94](https://github.com/cooklang/cookcli/issues/94)
* shopping list ([4b54689](https://github.com/cooklang/cookcli/commit/4b54689d981ea2cb8adfa89ab8fe5515de1a2ee8))
* upgraded parser ([d6c791f](https://github.com/cooklang/cookcli/commit/d6c791fd4c5ffd415c51fd03aa06d9a9478c36bd))
* use macos12 ([20a45d1](https://github.com/cooklang/cookcli/commit/20a45d108360de68ebe3efdbdfc2a5eef1c8226d))
* version ([84996f9](https://github.com/cooklang/cookcli/commit/84996f9b2fb3a54bc7d6868c32855ee4dec8b602))

## [0.8.1](https://github.com/cooklang/cookcli/compare/v0.8.0...v0.8.1) (2025-01-26)


### Bug Fixes

* shopping list ([4b54689](https://github.com/cooklang/cookcli/commit/4b54689d981ea2cb8adfa89ab8fe5515de1a2ee8))
* upgraded parser ([d6c791f](https://github.com/cooklang/cookcli/commit/d6c791fd4c5ffd415c51fd03aa06d9a9478c36bd))
* version ([84996f9](https://github.com/cooklang/cookcli/commit/84996f9b2fb3a54bc7d6868c32855ee4dec8b602))

## [0.8.0](https://github.com/cooklang/cookcli/compare/v0.7.1...v0.8.0) (2024-01-14)


### Features

* add cache ([91ec988](https://github.com/cooklang/cookcli/commit/91ec988b5bcbdf089c061761ce25e19b53e853a8))
* correct repo name ([d6a4d0d](https://github.com/cooklang/cookcli/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* disable testing mode ([c46bf05](https://github.com/cooklang/cookcli/commit/c46bf05e1107f57f56f5490ff8ffd74c8c15f748))
* test release ([e86c34b](https://github.com/cooklang/cookcli/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))


### Bug Fixes

* log to stdout using tracing subscriber. ([2e3ddab](https://github.com/cooklang/cookcli/commit/2e3ddab44680231f9dbbca462c9b15ea1c3947b7)), closes [#94](https://github.com/cooklang/cookcli/issues/94)

## [0.7.1](https://github.com/cooklang/cookcli/compare/v0.7.0...v0.7.1) (2024-01-13)


### Bug Fixes

* log to stdout using tracing subscriber. ([2e3ddab](https://github.com/cooklang/cookcli/commit/2e3ddab44680231f9dbbca462c9b15ea1c3947b7)), closes [#94](https://github.com/cooklang/cookcli/issues/94)

## [0.7.0](https://github.com/cooklang/cookcli/compare/v0.6.0...v0.7.0) (2023-12-11)


### Features

* add cache ([91ec988](https://github.com/cooklang/cookcli/commit/91ec988b5bcbdf089c061761ce25e19b53e853a8))
* correct repo name ([d6a4d0d](https://github.com/cooklang/cookcli/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* disable testing mode ([c46bf05](https://github.com/cooklang/cookcli/commit/c46bf05e1107f57f56f5490ff8ffd74c8c15f748))
* test release ([e86c34b](https://github.com/cooklang/cookcli/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))

## [0.6.0](https://github.com/cooklang/cookcli/compare/v0.5.0...v0.6.0) (2023-12-11)


### Features

* add cache ([91ec988](https://github.com/cooklang/cookcli/commit/91ec988b5bcbdf089c061761ce25e19b53e853a8))
* disable testing mode ([c46bf05](https://github.com/cooklang/cookcli/commit/c46bf05e1107f57f56f5490ff8ffd74c8c15f748))

## [0.5.0](https://github.com/cooklang/CookCLI/compare/v0.4.0...v0.5.0) (2023-11-22)


### Features

* correct repo name ([d6a4d0d](https://github.com/cooklang/CookCLI/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* test release ([e86c34b](https://github.com/cooklang/CookCLI/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))

## [0.4.0](https://github.com/cooklang/CookCLI/compare/v0.3.0...v0.4.0) (2023-11-22)


### Features

* correct repo name ([d6a4d0d](https://github.com/cooklang/CookCLI/commit/d6a4d0d24c001a6fbc0e667e591e0919c11b3b58))
* test release ([e86c34b](https://github.com/cooklang/CookCLI/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))

## [0.3.0](https://github.com/cooklang/CookCLI/compare/v0.2.1...v0.3.0) (2023-11-22)


### Features

* test release ([e86c34b](https://github.com/cooklang/CookCLI/commit/e86c34be1e58b8e4fb1ae2e9a0fef20665610183))
