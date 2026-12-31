const audio = document.querySelector('#background-audio');
const pattern = document.querySelector('#test-pattern');
const enter = document.querySelector('#enter-site');

pattern.inert = true;

enter.addEventListener('click', () => {
  startBackgroundAudio();
  enter.inert = true;
  document.documentElement.classList.remove('entering');
  pattern.inert = false;
  pattern.focus();
}, { once: true });

async function startBackgroundAudio() {
  try {
    const audioContext = new AudioContext();
    const source = audioContext.createMediaElementSource(audio);
    const gain = audioContext.createGain();
    gain.gain.value = 0.117;
    source.connect(gain).connect(audioContext.destination);

    await Promise.all([audioContext.resume(), audio.play()]);
  } catch (error) {
    console.warn('Could not start background audio', error);
  }
}
