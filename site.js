const scriptUrl = new URL(document.currentScript.src);
document.documentElement.classList.add('entering');

document.addEventListener('DOMContentLoaded', async () => {
  const bindingUrl = new URL('assets/wasm/uralabrat.js', scriptUrl);
  const wasmUrl = new URL('assets/wasm/uralabrat_bg.wasm', scriptUrl);
  bindingUrl.search = wasmUrl.search = scriptUrl.search;

  try {
    const { default: init } = await import(bindingUrl.href);
    await init({ module_or_path: wasmUrl });
  } catch (error) {
    document.documentElement.classList.remove('entering');
    console.error('Could not initialise the homepage', error);
  }
}, { once: true });
