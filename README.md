# uralabrat
Web site for uralabrat

## Build and preview

Use Rustup and the `wasm-bindgen` CLI version matching `Cargo.lock` (currently
`0.2.130`). The toolchain file declares the WebAssembly target.

```sh
cargo install wasm-bindgen-cli --version 0.2.130 --locked
make build
make serve
```

Open [http://127.0.0.1:8000](http://127.0.0.1:8000). Run `make dev` to
format and check Rust, or `make check` to check without formatting.

GitHub Pages serves the generated pair in `assets/wasm/` directly. Include
both files when publishing a Rust change and increment the `site.js` version
in `index.html`. The loader passes that version to both generated files.

The homepage test pattern is a PNG rendering of
[Philips PM5544 by ebnz and Wikimedia Commons contributors](https://commons.wikimedia.org/wiki/File:Philips_PM5544.svg),
used under [CC BY 2.5](https://creativecommons.org/licenses/by/2.5/).
